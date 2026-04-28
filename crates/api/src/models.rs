use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RequestKind {
    DataPipeline,
    Analytics,
    Metric,
    MlModel,
    AiReadyDataset,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DataClassification {
    Public,
    Internal,
    Confidential,
    FederalContractInformation,
    ControlledUnclassifiedInformation,
    Pii,
    Phi,
    ExportControlled,
    StateRegulated,
    AiTrainingRestricted,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RegulatoryDriver {
    #[serde(rename = "cmmc_level_2")]
    CmmcLevel2,
    #[serde(rename = "nist_sp_800_171")]
    NistSp800171,
    #[serde(rename = "dfars_252_204_7012")]
    Dfars2522047012,
    FederalCuiProgram,
    StateBreachNotification,
    StateConsumerPrivacy,
    Hipaa,
    Glba,
    Ferpa,
    Cjis,
    #[serde(rename = "irs_1075")]
    Irs1075,
    PciDss,
    ExportControl,
    InternalPolicy,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SensitiveDataType {
    DirectIdentifier,
    GovernmentId,
    FinancialAccount,
    Credentials,
    Health,
    Biometric,
    Genetic,
    PreciseGeolocation,
    ChildData,
    Education,
    Employment,
    RaceEthnicity,
    ReligiousBelief,
    SexualOrientation,
    CitizenshipImmigration,
    CriminalJustice,
    UnionMembership,
    OnlineIdentifier,
    ConsumerProfile,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IntakeStatus {
    Submitted,
    GovernanceReview,
    SecurityReview,
    ArchitectureReview,
    ApprovedForBuild,
    InDelivery,
    Validating,
    Released,
    Rejected,
    Archived,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RequiredReview {
    DataOwner,
    DataSteward,
    Security,
    Privacy,
    Architecture,
    AiGovernance,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewDecision {
    Approved,
    Rejected,
    NeedsChanges,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ClarificationStatus {
    Open,
    Resolved,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct GovernanceProfile {
    #[serde(default)]
    pub state_jurisdictions: Vec<String>,
    #[serde(default)]
    pub regulatory_drivers: Vec<RegulatoryDriver>,
    #[serde(default)]
    pub sensitive_data_types: Vec<SensitiveDataType>,
    #[serde(default)]
    pub cui_categories: Vec<String>,
    #[serde(default)]
    pub cui_specified: bool,
    #[serde(default)]
    pub retention_requirement: Option<String>,
    #[serde(default)]
    pub data_residency_requirement: Option<String>,
    #[serde(default)]
    pub operational_constraints: OperationalConstraints,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct OperationalConstraints {
    #[serde(default)]
    pub external_sharing: bool,
    #[serde(default)]
    pub cross_border_transfer: bool,
    #[serde(default)]
    pub legal_hold: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct IntakeRequestCreate {
    pub title: String,
    pub summary: String,
    pub request_kind: RequestKind,
    pub business_sponsor: String,
    pub data_owner: String,
    pub data_sources: Vec<String>,
    pub intended_use: String,
    pub classifications: Vec<DataClassification>,
    pub contains_cui: bool,
    pub contains_pii: bool,
    pub ai_training_approved: bool,
    #[serde(default)]
    pub governance_profile: GovernanceProfile,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct IntakeRequest {
    pub id: Uuid,
    pub title: String,
    pub summary: String,
    pub request_kind: RequestKind,
    pub status: IntakeStatus,
    pub business_sponsor: String,
    pub data_owner: String,
    pub requested_by: String,
    pub data_sources: Vec<String>,
    pub intended_use: String,
    pub classifications: Vec<DataClassification>,
    pub contains_cui: bool,
    pub contains_pii: bool,
    pub ai_training_approved: bool,
    pub governance_profile: GovernanceProfile,
    pub required_reviews: Vec<RequiredReview>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ReviewDecisionCreate {
    pub review_type: RequiredReview,
    pub decision: ReviewDecision,
    pub comment: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct IntakeReview {
    pub id: Uuid,
    pub intake_request_id: Uuid,
    pub review_type: RequiredReview,
    pub decision: ReviewDecision,
    pub reviewer_subject: String,
    pub reviewer_role: String,
    pub comment: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct StatusTransitionCreate {
    pub to_status: IntakeStatus,
    pub reason: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct StatusTransitionEvent {
    pub id: Uuid,
    pub intake_request_id: Uuid,
    pub from_status: Option<IntakeStatus>,
    pub to_status: IntakeStatus,
    pub transitioned_by: String,
    pub actor_role: String,
    pub reason: String,
    pub automatic: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct WorkflowAssignmentCreate {
    pub queue_role: String,
    pub queue_action: String,
    #[serde(default)]
    pub pending_review: Option<RequiredReview>,
    pub assignee_subject: String,
    #[serde(default)]
    pub assignee_email: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct WorkflowAssignment {
    pub id: Uuid,
    pub intake_request_id: Uuid,
    pub queue_role: String,
    pub queue_action: String,
    pub review_type: Option<RequiredReview>,
    pub assignee_subject: String,
    pub assignee_email: Option<String>,
    pub assigned_by: String,
    pub note: Option<String>,
    pub active: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ClarificationCreate {
    pub queue_role: String,
    pub queue_action: String,
    #[serde(default)]
    pub pending_review: Option<RequiredReview>,
    pub question: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ClarificationResponseCreate {
    pub response: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ClarificationItem {
    pub id: Uuid,
    pub intake_request_id: Uuid,
    pub queue_role: String,
    pub queue_action: String,
    pub review_type: Option<RequiredReview>,
    pub question: String,
    pub requested_by: String,
    pub requested_role: String,
    pub response: Option<String>,
    pub response_by: Option<String>,
    pub status: ClarificationStatus,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceType {
    DocumentLink,
    SystemReference,
    ControlAttestation,
    DataLineage,
    ReviewNote,
    Other,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EvidenceItemCreate {
    pub evidence_type: EvidenceType,
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub uri: Option<String>,
    #[serde(default)]
    pub obligation_id: Option<String>,
    #[serde(default)]
    pub control_mapping: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EvidenceItem {
    pub id: Uuid,
    pub intake_request_id: Uuid,
    pub obligation_id: Option<String>,
    pub control_mapping: Option<String>,
    pub evidence_type: EvidenceType,
    pub title: String,
    pub description: Option<String>,
    pub uri: Option<String>,
    pub submitted_by: String,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

#[derive(Clone, Debug, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub service: &'static str,
}

impl EvidenceItemCreate {
    pub fn validate(&self) -> Result<(), String> {
        require_text("title", &self.title)?;

        if self.title.trim().len() > 240 {
            return Err("title must be 240 characters or fewer".to_owned());
        }

        validate_optional_text("description", self.description.as_deref(), 4_000)?;
        validate_optional_text("uri", self.uri.as_deref(), 2_048)?;
        validate_optional_text("obligation_id", self.obligation_id.as_deref(), 160)?;
        validate_optional_text("control_mapping", self.control_mapping.as_deref(), 240)?;

        if self
            .description
            .as_deref()
            .map(str::trim)
            .unwrap_or_default()
            .is_empty()
            && self
                .uri
                .as_deref()
                .map(str::trim)
                .unwrap_or_default()
                .is_empty()
        {
            return Err("evidence requires a description or uri".to_owned());
        }

        Ok(())
    }
}

impl ReviewDecisionCreate {
    pub fn validate(&self) -> Result<(), String> {
        if let Some(comment) = &self.comment
            && comment.len() > 4_000
        {
            return Err("comment must be 4000 characters or fewer".to_owned());
        }

        Ok(())
    }
}

impl StatusTransitionCreate {
    pub fn validate(&self) -> Result<(), String> {
        require_text("reason", &self.reason)?;

        if self.reason.trim().len() > 4_000 {
            return Err("reason must be 4000 characters or fewer".to_owned());
        }

        Ok(())
    }
}

impl WorkflowAssignmentCreate {
    pub fn validate(&self) -> Result<(), String> {
        require_text("queue_role", &self.queue_role)?;
        require_text("queue_action", &self.queue_action)?;
        require_text("assignee_subject", &self.assignee_subject)?;

        validate_optional_text("assignee_email", self.assignee_email.as_deref(), 320)?;
        validate_optional_text("note", self.note.as_deref(), 2_000)?;

        if self.queue_role.trim().len() > 80 {
            return Err("queue_role must be 80 characters or fewer".to_owned());
        }

        if self.queue_action.trim().len() > 80 {
            return Err("queue_action must be 80 characters or fewer".to_owned());
        }

        if self.assignee_subject.trim().len() > 240 {
            return Err("assignee_subject must be 240 characters or fewer".to_owned());
        }

        Ok(())
    }
}

impl ClarificationCreate {
    pub fn validate(&self) -> Result<(), String> {
        require_text("queue_role", &self.queue_role)?;
        require_text("queue_action", &self.queue_action)?;
        require_text("question", &self.question)?;

        if self.queue_role.trim().len() > 80 {
            return Err("queue_role must be 80 characters or fewer".to_owned());
        }

        if self.queue_action.trim().len() > 80 {
            return Err("queue_action must be 80 characters or fewer".to_owned());
        }

        if self.question.trim().len() > 4_000 {
            return Err("question must be 4000 characters or fewer".to_owned());
        }

        Ok(())
    }
}

impl ClarificationResponseCreate {
    pub fn validate(&self) -> Result<(), String> {
        require_text("response", &self.response)?;

        if self.response.trim().len() > 4_000 {
            return Err("response must be 4000 characters or fewer".to_owned());
        }

        Ok(())
    }
}

impl GovernanceProfile {
    pub fn validate(&self, contains_cui: bool, contains_pii: bool) -> Result<(), String> {
        for state in &self.state_jurisdictions {
            if !is_valid_state_jurisdiction(state) {
                return Err(format!(
                    "state_jurisdictions must use US-XX state codes or US-ALL, got {state}"
                ));
            }
        }

        if contains_pii && self.state_jurisdictions.is_empty() {
            return Err(
                "PII requests require at least one state jurisdiction or US-ALL".to_owned(),
            );
        }

        if contains_cui && self.cui_categories.is_empty() {
            return Err("CUI requests require at least one CUI category or subcategory".to_owned());
        }

        if self.operational_constraints.cross_border_transfer
            && self.data_residency_requirement.is_none()
        {
            return Err(
                "cross_border_transfer requires a data_residency_requirement note".to_owned(),
            );
        }

        Ok(())
    }
}

impl IntakeRequestCreate {
    pub fn validate(&self) -> Result<(), String> {
        require_text("title", &self.title)?;
        require_text("summary", &self.summary)?;
        require_text("business_sponsor", &self.business_sponsor)?;
        require_text("data_owner", &self.data_owner)?;
        require_text("intended_use", &self.intended_use)?;

        if self.data_sources.is_empty() {
            return Err("at least one data source is required".to_owned());
        }

        if self.classifications.is_empty() {
            return Err("at least one data classification is required".to_owned());
        }

        if self.contains_cui
            && !self.classifications.iter().any(|classification| {
                matches!(
                    classification,
                    DataClassification::ControlledUnclassifiedInformation
                )
            })
        {
            return Err(
                "contains_cui requires controlled_unclassified_information classification"
                    .to_owned(),
            );
        }

        if self.contains_pii
            && !self
                .classifications
                .iter()
                .any(|classification| matches!(classification, DataClassification::Pii))
        {
            return Err("contains_pii requires pii classification".to_owned());
        }

        self.governance_profile
            .validate(self.contains_cui, self.contains_pii)?;

        Ok(())
    }

    #[must_use]
    pub fn required_reviews(&self) -> Vec<RequiredReview> {
        let mut reviews = vec![
            RequiredReview::DataOwner,
            RequiredReview::DataSteward,
            RequiredReview::Architecture,
        ];

        if self.contains_cui
            || self.classifications.iter().any(|classification| {
                matches!(
                    classification,
                    DataClassification::ControlledUnclassifiedInformation
                        | DataClassification::FederalContractInformation
                        | DataClassification::ExportControlled
                )
            })
        {
            reviews.push(RequiredReview::Security);
        }

        if self.contains_pii
            || self
                .governance_profile
                .operational_constraints
                .external_sharing
            || self
                .governance_profile
                .operational_constraints
                .cross_border_transfer
            || self.classifications.iter().any(|classification| {
                matches!(
                    classification,
                    DataClassification::Pii
                        | DataClassification::Phi
                        | DataClassification::StateRegulated
                )
            })
        {
            reviews.push(RequiredReview::Privacy);
        }

        if matches!(
            self.request_kind,
            RequestKind::MlModel | RequestKind::AiReadyDataset
        ) || !self.ai_training_approved
            || self
                .governance_profile
                .sensitive_data_types
                .iter()
                .any(|data_type| {
                    matches!(
                        data_type,
                        SensitiveDataType::Biometric
                            | SensitiveDataType::Genetic
                            | SensitiveDataType::ChildData
                            | SensitiveDataType::ConsumerProfile
                    )
                })
        {
            reviews.push(RequiredReview::AiGovernance);
        }

        reviews
    }

    #[must_use]
    pub fn initial_status(&self) -> IntakeStatus {
        let reviews = self.required_reviews();
        if reviews.iter().any(|review| {
            matches!(
                review,
                RequiredReview::DataOwner
                    | RequiredReview::DataSteward
                    | RequiredReview::Security
                    | RequiredReview::Privacy
                    | RequiredReview::AiGovernance
            )
        }) {
            IntakeStatus::GovernanceReview
        } else {
            IntakeStatus::ArchitectureReview
        }
    }
}

fn require_text(field: &str, value: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        Err(format!("{field} is required"))
    } else {
        Ok(())
    }
}

fn validate_optional_text(
    field: &str,
    value: Option<&str>,
    max_length: usize,
) -> Result<(), String> {
    if let Some(value) = value
        && value.trim().len() > max_length
    {
        return Err(format!("{field} must be {max_length} characters or fewer"));
    }

    Ok(())
}

fn is_valid_state_jurisdiction(value: &str) -> bool {
    matches!(
        value,
        "US-ALL"
            | "US-AL"
            | "US-AK"
            | "US-AZ"
            | "US-AR"
            | "US-CA"
            | "US-CO"
            | "US-CT"
            | "US-DE"
            | "US-FL"
            | "US-GA"
            | "US-HI"
            | "US-ID"
            | "US-IL"
            | "US-IN"
            | "US-IA"
            | "US-KS"
            | "US-KY"
            | "US-LA"
            | "US-ME"
            | "US-MD"
            | "US-MA"
            | "US-MI"
            | "US-MN"
            | "US-MS"
            | "US-MO"
            | "US-MT"
            | "US-NE"
            | "US-NV"
            | "US-NH"
            | "US-NJ"
            | "US-NM"
            | "US-NY"
            | "US-NC"
            | "US-ND"
            | "US-OH"
            | "US-OK"
            | "US-OR"
            | "US-PA"
            | "US-RI"
            | "US-SC"
            | "US-SD"
            | "US-TN"
            | "US-TX"
            | "US-UT"
            | "US-VT"
            | "US-VA"
            | "US-WA"
            | "US-WV"
            | "US-WI"
            | "US-WY"
            | "US-DC"
            | "US-GU"
            | "US-PR"
            | "US-VI"
    )
}
