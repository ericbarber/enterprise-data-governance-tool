use axum::{
    extract::{FromRef, FromRequestParts},
    http::{HeaderMap, request::Parts},
};

use crate::{
    config::AuthMode,
    error::{ApiError, ApiResult},
    state::AppState,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Principal {
    pub subject: String,
    pub email: Option<String>,
    pub display_name: Option<String>,
    pub roles: Vec<AppRole>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AppRole {
    Requester,
    DataOwner,
    DataSteward,
    SecurityOfficer,
    PrivacyReviewer,
    AiGovernanceReviewer,
    Architect,
    Builder,
    Auditor,
    Admin,
}

impl Principal {
    #[must_use]
    pub fn has_any_role(&self, roles: &[AppRole]) -> bool {
        self.roles.iter().any(|role| roles.contains(role))
    }
}

impl FromRequestParts<AppState> for Principal {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> ApiResult<Self> {
        match state.config.auth_mode {
            AuthMode::Development => principal_from_dev_headers(&parts.headers),
            AuthMode::Oidc => Err(ApiError::unauthorized(
                "OIDC token validation is not implemented in this foundation slice",
            )),
        }
    }
}

impl FromRef<AppState> for AuthMode {
    fn from_ref(state: &AppState) -> Self {
        state.config.auth_mode.clone()
    }
}

fn principal_from_dev_headers(headers: &HeaderMap) -> ApiResult<Principal> {
    let subject = header_value(headers, "x-dev-subject").unwrap_or_else(|| "local-user".to_owned());
    let email = header_value(headers, "x-dev-email");
    let display_name = header_value(headers, "x-dev-display-name");
    let roles = header_value(headers, "x-dev-roles")
        .map(|value| parse_roles(&value))
        .transpose()?
        .unwrap_or_else(|| vec![AppRole::Requester, AppRole::Admin]);

    Ok(Principal {
        subject,
        email,
        display_name,
        roles,
    })
}

fn header_value(headers: &HeaderMap, key: &str) -> Option<String> {
    headers
        .get(key)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

fn parse_roles(value: &str) -> ApiResult<Vec<AppRole>> {
    value
        .split(',')
        .map(str::trim)
        .filter(|role| !role.is_empty())
        .map(|role| match role {
            "requester" => Ok(AppRole::Requester),
            "data_owner" => Ok(AppRole::DataOwner),
            "data_steward" => Ok(AppRole::DataSteward),
            "security_officer" => Ok(AppRole::SecurityOfficer),
            "privacy_reviewer" => Ok(AppRole::PrivacyReviewer),
            "ai_governance_reviewer" => Ok(AppRole::AiGovernanceReviewer),
            "architect" => Ok(AppRole::Architect),
            "builder" => Ok(AppRole::Builder),
            "auditor" => Ok(AppRole::Auditor),
            "admin" => Ok(AppRole::Admin),
            other => Err(ApiError::bad_request(format!(
                "unknown development role {other}"
            ))),
        })
        .collect()
}
