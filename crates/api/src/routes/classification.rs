use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    error::{ApiError, ApiResult},
    models::{IntakeRequest, IntakeRequestCreate, RequiredReview},
};

pub async fn catalog() -> Json<Value> {
    Json(
        serde_json::from_str(include_str!("../classification_catalog.json"))
            .expect("embedded classification catalog must be valid JSON"),
    )
}

pub async fn obligation_matrix() -> Json<ObligationMatrix> {
    Json(matrix())
}

pub async fn evaluate(
    Json(payload): Json<IntakeRequestCreate>,
) -> ApiResult<Json<ObligationEvaluation>> {
    payload.validate().map_err(ApiError::bad_request)?;

    Ok(Json(evaluate_payload(&payload)))
}

pub(crate) fn evaluate_intake_request(request: &IntakeRequest) -> ObligationEvaluation {
    let payload = IntakeRequestCreate {
        title: request.title.clone(),
        summary: request.summary.clone(),
        request_kind: request.request_kind.clone(),
        business_sponsor: request.business_sponsor.clone(),
        data_owner: request.data_owner.clone(),
        data_sources: request.data_sources.clone(),
        intended_use: request.intended_use.clone(),
        classifications: request.classifications.clone(),
        contains_cui: request.contains_cui,
        contains_pii: request.contains_pii,
        ai_training_approved: request.ai_training_approved,
        governance_profile: request.governance_profile.clone(),
    };

    evaluate_payload(&payload)
}

pub(crate) fn evaluate_payload(payload: &IntakeRequestCreate) -> ObligationEvaluation {
    let matrix = matrix();
    let mut obligations = Vec::new();
    let mut required_reviews = payload.required_reviews();

    for rule in matrix.rules {
        if rule.applies_to(payload) {
            for review in &rule.required_reviews {
                if !required_reviews.contains(review) {
                    required_reviews.push(review.clone());
                }
            }

            obligations.push(rule.into_matched(&matrix.sources));
        }
    }

    ObligationEvaluation {
        matrix_version: matrix.version,
        required_reviews,
        obligations,
    }
}

fn matrix() -> ObligationMatrix {
    serde_json::from_str(include_str!("../obligation_matrix.json"))
        .expect("embedded obligation matrix must be valid JSON")
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ObligationMatrix {
    pub version: String,
    pub last_reviewed: String,
    pub notice: String,
    pub rules: Vec<ObligationRule>,
    pub sources: std::collections::HashMap<String, String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ObligationRule {
    pub id: String,
    pub title: String,
    pub severity: String,
    pub rationale: String,
    pub applies_when: AppliesWhen,
    pub required_reviews: Vec<RequiredReview>,
    pub evidence: Vec<String>,
    pub control_mappings: Vec<String>,
    pub source_refs: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct AppliesWhen {
    #[serde(default)]
    pub contains_cui: Option<bool>,
    #[serde(default)]
    pub contains_pii: Option<bool>,
    #[serde(default)]
    pub ai_training_approved: Option<bool>,
    #[serde(default)]
    pub external_sharing: Option<bool>,
    #[serde(default)]
    pub cross_border_transfer: Option<bool>,
    #[serde(default)]
    pub legal_hold: Option<bool>,
    #[serde(default)]
    pub retention_required: Option<bool>,
    #[serde(default)]
    pub any_request_kinds: Vec<String>,
    #[serde(default)]
    pub any_classifications: Vec<String>,
    #[serde(default)]
    pub any_regulatory_drivers: Vec<String>,
    #[serde(default)]
    pub any_sensitive_data_types: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ObligationEvaluation {
    pub matrix_version: String,
    pub required_reviews: Vec<RequiredReview>,
    pub obligations: Vec<MatchedObligation>,
}

#[derive(Clone, Debug, Serialize)]
pub struct MatchedObligation {
    pub id: String,
    pub title: String,
    pub severity: String,
    pub rationale: String,
    pub required_reviews: Vec<RequiredReview>,
    pub evidence: Vec<String>,
    pub control_mappings: Vec<String>,
    pub sources: Vec<String>,
}

impl ObligationRule {
    fn applies_to(&self, payload: &IntakeRequestCreate) -> bool {
        let constraints = &payload.governance_profile.operational_constraints;

        bool_matches(self.applies_when.contains_cui, payload.contains_cui)
            && bool_matches(self.applies_when.contains_pii, payload.contains_pii)
            && bool_matches(
                self.applies_when.ai_training_approved,
                payload.ai_training_approved,
            )
            && bool_matches(
                self.applies_when.external_sharing,
                constraints.external_sharing,
            )
            && bool_matches(
                self.applies_when.cross_border_transfer,
                constraints.cross_border_transfer,
            )
            && bool_matches(self.applies_when.legal_hold, constraints.legal_hold)
            && bool_matches(
                self.applies_when.retention_required,
                payload
                    .governance_profile
                    .retention_requirement
                    .as_deref()
                    .is_some_and(|value| !value.trim().is_empty()),
            )
            && any_matches(
                &self.applies_when.any_request_kinds,
                [serde_json::to_value(&payload.request_kind).expect("request kind serializes")]
                    .iter(),
            )
            && any_matches(
                &self.applies_when.any_classifications,
                payload
                    .classifications
                    .iter()
                    .map(|value| serde_json::to_value(value).expect("classification serializes"))
                    .collect::<Vec<_>>()
                    .iter(),
            )
            && any_matches(
                &self.applies_when.any_regulatory_drivers,
                payload
                    .governance_profile
                    .regulatory_drivers
                    .iter()
                    .map(|value| serde_json::to_value(value).expect("driver serializes"))
                    .collect::<Vec<_>>()
                    .iter(),
            )
            && any_matches(
                &self.applies_when.any_sensitive_data_types,
                payload
                    .governance_profile
                    .sensitive_data_types
                    .iter()
                    .map(|value| serde_json::to_value(value).expect("data type serializes"))
                    .collect::<Vec<_>>()
                    .iter(),
            )
    }

    fn into_matched(
        self,
        source_lookup: &std::collections::HashMap<String, String>,
    ) -> MatchedObligation {
        MatchedObligation {
            id: self.id,
            title: self.title,
            severity: self.severity,
            rationale: self.rationale,
            required_reviews: self.required_reviews,
            evidence: self.evidence,
            control_mappings: self.control_mappings,
            sources: self
                .source_refs
                .into_iter()
                .filter_map(|source| source_lookup.get(&source).cloned())
                .collect(),
        }
    }
}

fn bool_matches(expected: Option<bool>, actual: bool) -> bool {
    expected.is_none_or(|expected| expected == actual)
}

fn any_matches<'a>(
    expected: &[String],
    actual: impl IntoIterator<Item = &'a serde_json::Value>,
) -> bool {
    if expected.is_empty() {
        return true;
    }

    actual.into_iter().any(|value| {
        value
            .as_str()
            .is_some_and(|actual_value| expected.iter().any(|expected| expected == actual_value))
    })
}
