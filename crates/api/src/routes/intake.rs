use std::collections::HashMap;

use axum::{
    Json,
    extract::{Path, State},
};
use serde_json::json;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::{
    auth::{AppRole, Principal},
    error::{ApiError, ApiResult},
    models::{
        ClarificationCreate, ClarificationItem, ClarificationResponseCreate, ClarificationStatus,
        EvidenceItem, EvidenceItemCreate, IntakeRequest, IntakeRequestCreate, IntakeReview,
        IntakeStatus, RequiredReview, ReviewDecision, ReviewDecisionCreate, StatusTransitionCreate,
        StatusTransitionEvent, WorkflowAssignment, WorkflowAssignmentCreate,
    },
    state::AppState,
};

use super::classification::{self, MatchedObligation};

const RESUBMISSION_ROLES: &[AppRole] = &[
    AppRole::Requester,
    AppRole::DataOwner,
    AppRole::DataSteward,
    AppRole::Admin,
];
const APPROVAL_ROLES: &[AppRole] = &[AppRole::Architect, AppRole::Admin];
const DELIVERY_ROLES: &[AppRole] = &[AppRole::Builder, AppRole::Architect, AppRole::Admin];
const RELEASE_ROLES: &[AppRole] = &[AppRole::Architect, AppRole::SecurityOfficer, AppRole::Admin];
const ADMIN_ROLES: &[AppRole] = &[AppRole::Admin];

struct StatusTransitionRecord<'a> {
    intake_request_id: Uuid,
    from_status: Option<&'a IntakeStatus>,
    to_status: &'a IntakeStatus,
    reason: &'a str,
    automatic: bool,
    actor_role: &'a str,
}

struct AssignmentScope {
    queue_role: String,
    queue_action: String,
    review_type: Option<RequiredReview>,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct WorkflowQueueResponse {
    #[serde(with = "time::serde::rfc3339")]
    generated_at: OffsetDateTime,
    summary: WorkflowQueueSummary,
    items: Vec<WorkflowQueueItem>,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct WorkflowQueueSummary {
    total: usize,
    overdue: usize,
    due_soon: usize,
    on_track: usize,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct WorkflowQueueItem {
    request_id: Uuid,
    title: String,
    summary: String,
    request_kind: crate::models::RequestKind,
    status: IntakeStatus,
    queue_role: String,
    queue_action: String,
    queue_reason: String,
    pending_review: Option<RequiredReview>,
    pending_reviews: Vec<RequiredReview>,
    sla_hours: i64,
    age_hours: i64,
    #[serde(with = "time::serde::rfc3339")]
    due_at: OffsetDateTime,
    sla_status: SlaStatus,
    assignment_id: Option<Uuid>,
    assignee_subject: Option<String>,
    assignee_email: Option<String>,
    assignment_note: Option<String>,
    open_clarification_count: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SlaStatus {
    OnTrack,
    DueSoon,
    Overdue,
}

pub async fn create_intake_request(
    State(state): State<AppState>,
    principal: Principal,
    Json(payload): Json<IntakeRequestCreate>,
) -> ApiResult<Json<IntakeRequest>> {
    require_role(
        &principal,
        &[
            AppRole::Requester,
            AppRole::DataOwner,
            AppRole::DataSteward,
            AppRole::Admin,
        ],
    )?;

    payload.validate().map_err(ApiError::bad_request)?;

    let id = Uuid::new_v4();
    let now = OffsetDateTime::now_utc();
    let required_reviews = payload.required_reviews();
    let status = payload.initial_status();
    let requested_by = principal
        .email
        .clone()
        .unwrap_or_else(|| principal.subject.clone());

    let request_kind = serde_json::to_value(&payload.request_kind)
        .map_err(|error| ApiError::bad_request(error.to_string()))?;
    let status_json =
        serde_json::to_value(&status).map_err(|error| ApiError::bad_request(error.to_string()))?;
    let classifications = serde_json::to_value(&payload.classifications)
        .map_err(|error| ApiError::bad_request(error.to_string()))?;
    let governance_profile = serde_json::to_value(&payload.governance_profile)
        .map_err(|error| ApiError::bad_request(error.to_string()))?;
    let required_reviews_json = serde_json::to_value(&required_reviews)
        .map_err(|error| ApiError::bad_request(error.to_string()))?;
    let data_sources = serde_json::to_value(&payload.data_sources)
        .map_err(|error| ApiError::bad_request(error.to_string()))?;

    let request: IntakeRequest = sqlx::query_as::<_, IntakeRequestRow>(
        r"
        insert into intake_requests (
            id,
            title,
            summary,
            request_kind,
            status,
            business_sponsor,
            data_owner,
            requested_by,
            data_sources,
            intended_use,
            classifications,
            contains_cui,
            contains_pii,
            ai_training_approved,
            governance_profile,
            required_reviews,
            created_at,
            updated_at
        )
        values (
            $1, $2, $3, $4, $5, $6, $7, $8, $9, $10,
            $11, $12, $13, $14, $15, $16, $17, $18
        )
        returning *
        ",
    )
    .bind(id)
    .bind(payload.title.trim())
    .bind(payload.summary.trim())
    .bind(request_kind)
    .bind(status_json)
    .bind(payload.business_sponsor.trim())
    .bind(payload.data_owner.trim())
    .bind(requested_by)
    .bind(data_sources)
    .bind(payload.intended_use.trim())
    .bind(classifications)
    .bind(payload.contains_cui)
    .bind(payload.contains_pii)
    .bind(payload.ai_training_approved)
    .bind(governance_profile)
    .bind(required_reviews_json)
    .bind(now)
    .bind(now)
    .fetch_one(&state.pool)
    .await?
    .try_into()?;

    record_request_created(&state, &principal, &request).await?;

    Ok(Json(request))
}

pub async fn list_intake_requests(
    State(state): State<AppState>,
    principal: Principal,
) -> ApiResult<Json<Vec<IntakeRequest>>> {
    require_role(
        &principal,
        &[
            AppRole::Requester,
            AppRole::DataOwner,
            AppRole::DataSteward,
            AppRole::SecurityOfficer,
            AppRole::PrivacyReviewer,
            AppRole::AiGovernanceReviewer,
            AppRole::Architect,
            AppRole::Auditor,
            AppRole::Admin,
        ],
    )?;

    fetch_recent_intake_requests(&state).await.map(Json)
}

pub async fn list_workflow_queue(
    State(state): State<AppState>,
    principal: Principal,
) -> ApiResult<Json<WorkflowQueueResponse>> {
    require_role(
        &principal,
        &[
            AppRole::Requester,
            AppRole::DataOwner,
            AppRole::DataSteward,
            AppRole::SecurityOfficer,
            AppRole::PrivacyReviewer,
            AppRole::AiGovernanceReviewer,
            AppRole::Architect,
            AppRole::Builder,
            AppRole::Auditor,
            AppRole::Admin,
        ],
    )?;

    let requests = fetch_recent_intake_requests(&state).await?;
    let now = OffsetDateTime::now_utc();
    let mut items = Vec::new();

    for request in requests {
        let reviews = fetch_reviews(&state, request.id).await?;
        let assignments = fetch_active_assignments(&state, request.id).await?;
        let clarifications = fetch_open_clarifications(&state, request.id).await?;
        items.extend(queue_items_for_request(
            &request,
            &reviews,
            &assignments,
            &clarifications,
            now,
        ));
    }

    if !principal.has_any_role(&[AppRole::Admin, AppRole::Auditor]) {
        items.retain(|item| principal_has_queue_role(&principal, &item.queue_role));
    }

    items.sort_by_key(|item| (sla_sort_key(item.sla_status), item.due_at));

    Ok(Json(WorkflowQueueResponse {
        generated_at: now,
        summary: workflow_queue_summary(&items),
        items,
    }))
}

pub async fn get_intake_request(
    State(state): State<AppState>,
    principal: Principal,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<IntakeRequest>> {
    require_role(
        &principal,
        &[
            AppRole::Requester,
            AppRole::DataOwner,
            AppRole::DataSteward,
            AppRole::SecurityOfficer,
            AppRole::PrivacyReviewer,
            AppRole::AiGovernanceReviewer,
            AppRole::Architect,
            AppRole::Auditor,
            AppRole::Admin,
        ],
    )?;

    let row = sqlx::query_as::<_, IntakeRequestRow>(
        r"
        select *
        from intake_requests
        where id = $1
        ",
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| ApiError::not_found("intake request not found"))?;

    row.try_into().map(Json)
}

pub async fn create_review(
    State(state): State<AppState>,
    principal: Principal,
    Path(id): Path<Uuid>,
    Json(payload): Json<ReviewDecisionCreate>,
) -> ApiResult<Json<IntakeRequest>> {
    payload.validate().map_err(ApiError::bad_request)?;

    let mut request = fetch_intake_request(&state, id).await?;
    if !request.required_reviews.contains(&payload.review_type) {
        return Err(ApiError::bad_request(
            "review_type is not required for this intake request",
        ));
    }

    let reviewer_role = require_review_role(&principal, &payload.review_type)?;
    let now = OffsetDateTime::now_utc();

    let review_type = serde_json::to_value(&payload.review_type)
        .map_err(|error| ApiError::bad_request(error.to_string()))?;
    let decision = serde_json::to_value(&payload.decision)
        .map_err(|error| ApiError::bad_request(error.to_string()))?;

    let review: IntakeReview = sqlx::query_as::<_, IntakeReviewRow>(
        r"
        insert into intake_reviews (
            id,
            intake_request_id,
            review_type,
            decision,
            reviewer_subject,
            reviewer_role,
            comment,
            created_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8)
        returning *
        ",
    )
    .bind(Uuid::new_v4())
    .bind(id)
    .bind(review_type)
    .bind(decision)
    .bind(&principal.subject)
    .bind(reviewer_role)
    .bind(payload.comment.as_deref().map(str::trim))
    .bind(now)
    .fetch_one(&state.pool)
    .await?
    .try_into()?;

    let reviews = fetch_reviews(&state, id).await?;
    let open_clarifications = fetch_open_clarifications(&state, id).await?;
    let next_status = derive_status(&request.required_reviews, &reviews, &open_clarifications);

    if request.status != next_status && is_review_managed_status(&request.status) {
        let reason = format!(
            "{} review recorded as {}.",
            review_type_label(&review.review_type),
            review_decision_label(&review.decision)
        );
        request = transition_request_status(
            &state,
            &principal,
            &request,
            next_status,
            &reason,
            true,
            reviewer_role,
        )
        .await?;
    }

    write_audit_event(
        &state,
        &principal,
        "intake_request.review_recorded",
        request.id,
        json!({
            "review_id": review.id,
            "review_type": review.review_type,
            "decision": review.decision,
            "status": request.status
        }),
    )
    .await?;

    Ok(Json(request))
}

pub async fn list_reviews(
    State(state): State<AppState>,
    principal: Principal,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Vec<IntakeReview>>> {
    require_role(
        &principal,
        &[
            AppRole::DataOwner,
            AppRole::DataSteward,
            AppRole::SecurityOfficer,
            AppRole::PrivacyReviewer,
            AppRole::AiGovernanceReviewer,
            AppRole::Architect,
            AppRole::Auditor,
            AppRole::Admin,
        ],
    )?;

    fetch_intake_request(&state, id).await?;
    fetch_reviews(&state, id).await.map(Json)
}

pub async fn create_transition(
    State(state): State<AppState>,
    principal: Principal,
    Path(id): Path<Uuid>,
    Json(payload): Json<StatusTransitionCreate>,
) -> ApiResult<Json<IntakeRequest>> {
    payload.validate().map_err(ApiError::bad_request)?;

    let request = fetch_intake_request(&state, id).await?;
    let reviews = fetch_reviews(&state, id).await?;
    let open_clarifications = fetch_open_clarifications(&state, id).await?;
    let actor_role = require_transition_role(&principal, &request, &payload.to_status)?;

    validate_manual_transition(&request, &reviews, &open_clarifications, &payload.to_status)?;
    if matches!(&payload.to_status, IntakeStatus::Released) {
        validate_release_readiness(&state, &request).await?;
    }

    let request = transition_request_status(
        &state,
        &principal,
        &request,
        payload.to_status,
        payload.reason.trim(),
        false,
        actor_role,
    )
    .await?;

    Ok(Json(request))
}

pub async fn list_transitions(
    State(state): State<AppState>,
    principal: Principal,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Vec<StatusTransitionEvent>>> {
    require_role(
        &principal,
        &[
            AppRole::Requester,
            AppRole::DataOwner,
            AppRole::DataSteward,
            AppRole::SecurityOfficer,
            AppRole::PrivacyReviewer,
            AppRole::AiGovernanceReviewer,
            AppRole::Architect,
            AppRole::Builder,
            AppRole::Auditor,
            AppRole::Admin,
        ],
    )?;

    fetch_intake_request(&state, id).await?;
    fetch_status_transitions(&state, id).await.map(Json)
}

pub async fn assign_workflow_item(
    State(state): State<AppState>,
    principal: Principal,
    Path(id): Path<Uuid>,
    Json(payload): Json<WorkflowAssignmentCreate>,
) -> ApiResult<Json<WorkflowAssignment>> {
    payload.validate().map_err(ApiError::bad_request)?;

    let request = fetch_intake_request(&state, id).await?;
    require_assignment_role(&principal, payload.queue_role.trim())?;

    let reviews = fetch_reviews(&state, id).await?;
    let assignments = fetch_active_assignments(&state, id).await?;
    let clarifications = fetch_open_clarifications(&state, id).await?;
    let queue_items = queue_items_for_request(
        &request,
        &reviews,
        &assignments,
        &clarifications,
        OffsetDateTime::now_utc(),
    );
    let scope = assignment_scope_from_payload(&payload);

    if !queue_items
        .iter()
        .any(|item| queue_item_matches_scope(item, &scope))
    {
        return Err(ApiError::bad_request(
            "assignment scope does not match an active workflow queue item",
        ));
    }

    let assignment = create_workflow_assignment(&state, &principal, id, &payload, &scope).await?;

    write_audit_event(
        &state,
        &principal,
        "intake_request.assignment_recorded",
        id,
        json!({
            "assignment_id": assignment.id,
            "queue_role": assignment.queue_role,
            "queue_action": assignment.queue_action,
            "review_type": assignment.review_type,
            "assignee_subject": assignment.assignee_subject,
            "assignee_email": assignment.assignee_email,
            "active": assignment.active
        }),
    )
    .await?;

    Ok(Json(assignment))
}

pub async fn list_assignments(
    State(state): State<AppState>,
    principal: Principal,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Vec<WorkflowAssignment>>> {
    require_role(
        &principal,
        &[
            AppRole::Requester,
            AppRole::DataOwner,
            AppRole::DataSteward,
            AppRole::SecurityOfficer,
            AppRole::PrivacyReviewer,
            AppRole::AiGovernanceReviewer,
            AppRole::Architect,
            AppRole::Builder,
            AppRole::Auditor,
            AppRole::Admin,
        ],
    )?;

    fetch_intake_request(&state, id).await?;
    fetch_assignments(&state, id).await.map(Json)
}

pub async fn create_clarification(
    State(state): State<AppState>,
    principal: Principal,
    Path(id): Path<Uuid>,
    Json(payload): Json<ClarificationCreate>,
) -> ApiResult<Json<ClarificationItem>> {
    payload.validate().map_err(ApiError::bad_request)?;

    if payload.queue_action.trim() == "answer_clarification" {
        return Err(ApiError::bad_request(
            "clarifications cannot be opened against a clarification response queue item",
        ));
    }

    let request = fetch_intake_request(&state, id).await?;
    require_assignment_role(&principal, payload.queue_role.trim())?;

    let reviews = fetch_reviews(&state, id).await?;
    let assignments = fetch_active_assignments(&state, id).await?;
    let clarifications = fetch_open_clarifications(&state, id).await?;
    let queue_items = queue_items_for_request(
        &request,
        &reviews,
        &assignments,
        &clarifications,
        OffsetDateTime::now_utc(),
    );
    let scope = clarification_scope_from_payload(&payload);

    if !queue_items
        .iter()
        .any(|item| queue_item_matches_scope(item, &scope))
    {
        return Err(ApiError::bad_request(
            "clarification scope does not match an active workflow queue item",
        ));
    }

    let clarification = create_clarification_item(&state, &principal, id, &payload, &scope).await?;

    write_audit_event(
        &state,
        &principal,
        "intake_request.clarification_requested",
        id,
        json!({
            "clarification_id": clarification.id,
            "queue_role": clarification.queue_role,
            "queue_action": clarification.queue_action,
            "review_type": clarification.review_type,
            "requested_role": clarification.requested_role,
            "status": clarification.status
        }),
    )
    .await?;

    Ok(Json(clarification))
}

pub async fn list_clarifications(
    State(state): State<AppState>,
    principal: Principal,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Vec<ClarificationItem>>> {
    require_role(
        &principal,
        &[
            AppRole::Requester,
            AppRole::DataOwner,
            AppRole::DataSteward,
            AppRole::SecurityOfficer,
            AppRole::PrivacyReviewer,
            AppRole::AiGovernanceReviewer,
            AppRole::Architect,
            AppRole::Builder,
            AppRole::Auditor,
            AppRole::Admin,
        ],
    )?;

    fetch_intake_request(&state, id).await?;
    fetch_clarifications(&state, id).await.map(Json)
}

pub async fn respond_clarification(
    State(state): State<AppState>,
    principal: Principal,
    Path((id, clarification_id)): Path<(Uuid, Uuid)>,
    Json(payload): Json<ClarificationResponseCreate>,
) -> ApiResult<Json<ClarificationItem>> {
    require_role(
        &principal,
        &[
            AppRole::Requester,
            AppRole::DataOwner,
            AppRole::DataSteward,
            AppRole::Admin,
        ],
    )?;
    payload.validate().map_err(ApiError::bad_request)?;

    let request = fetch_intake_request(&state, id).await?;
    let clarification =
        respond_clarification_item(&state, &principal, id, clarification_id, &payload).await?;

    if is_review_managed_status(&request.status) {
        let reviews = fetch_reviews(&state, id).await?;
        let open_clarifications = fetch_open_clarifications(&state, id).await?;
        let next_status = derive_status(&request.required_reviews, &reviews, &open_clarifications);

        if request.status != next_status {
            transition_request_status(
                &state,
                &principal,
                &request,
                next_status,
                "Clarification response recorded and workflow status re-evaluated.",
                true,
                principal_primary_role(&principal),
            )
            .await?;
        }
    }

    write_audit_event(
        &state,
        &principal,
        "intake_request.clarification_resolved",
        id,
        json!({
            "clarification_id": clarification.id,
            "queue_role": clarification.queue_role,
            "queue_action": clarification.queue_action,
            "review_type": clarification.review_type,
            "response_by": clarification.response_by,
            "status": clarification.status
        }),
    )
    .await?;

    Ok(Json(clarification))
}

pub async fn create_evidence(
    State(state): State<AppState>,
    principal: Principal,
    Path(id): Path<Uuid>,
    Json(payload): Json<EvidenceItemCreate>,
) -> ApiResult<Json<EvidenceItem>> {
    require_role(
        &principal,
        &[
            AppRole::Requester,
            AppRole::DataOwner,
            AppRole::DataSteward,
            AppRole::SecurityOfficer,
            AppRole::PrivacyReviewer,
            AppRole::AiGovernanceReviewer,
            AppRole::Architect,
            AppRole::Builder,
            AppRole::Admin,
        ],
    )?;
    payload.validate().map_err(ApiError::bad_request)?;
    fetch_intake_request(&state, id).await?;

    let evidence_type = serde_json::to_value(&payload.evidence_type)
        .map_err(|error| ApiError::bad_request(error.to_string()))?;
    let evidence_id = Uuid::new_v4();
    let now = OffsetDateTime::now_utc();
    let title = payload.title.trim().to_owned();
    let description = clean_optional(payload.description.as_deref());
    let uri = clean_optional(payload.uri.as_deref());
    let obligation_id = clean_optional(payload.obligation_id.as_deref());
    let control_mapping = clean_optional(payload.control_mapping.as_deref());

    let evidence: EvidenceItem = sqlx::query_as::<_, EvidenceItemRow>(
        r"
        insert into evidence_items (
            id,
            intake_request_id,
            obligation_id,
            control_mapping,
            evidence_type,
            title,
            description,
            uri,
            submitted_by,
            created_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        returning *
        ",
    )
    .bind(evidence_id)
    .bind(id)
    .bind(&obligation_id)
    .bind(&control_mapping)
    .bind(evidence_type)
    .bind(&title)
    .bind(&description)
    .bind(&uri)
    .bind(&principal.subject)
    .bind(now)
    .fetch_one(&state.pool)
    .await?
    .try_into()?;

    write_audit_event(
        &state,
        &principal,
        "intake_request.evidence_added",
        id,
        json!({
            "evidence_id": evidence.id,
            "evidence_type": evidence.evidence_type,
            "title": evidence.title,
            "obligation_id": evidence.obligation_id,
            "control_mapping": evidence.control_mapping
        }),
    )
    .await?;

    Ok(Json(evidence))
}

pub async fn list_evidence(
    State(state): State<AppState>,
    principal: Principal,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Vec<EvidenceItem>>> {
    require_role(
        &principal,
        &[
            AppRole::Requester,
            AppRole::DataOwner,
            AppRole::DataSteward,
            AppRole::SecurityOfficer,
            AppRole::PrivacyReviewer,
            AppRole::AiGovernanceReviewer,
            AppRole::Architect,
            AppRole::Builder,
            AppRole::Auditor,
            AppRole::Admin,
        ],
    )?;

    fetch_intake_request(&state, id).await?;
    fetch_evidence(&state, id).await.map(Json)
}

pub async fn get_assurance(
    State(state): State<AppState>,
    principal: Principal,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<AssuranceAssessment>> {
    require_role(
        &principal,
        &[
            AppRole::Requester,
            AppRole::DataOwner,
            AppRole::DataSteward,
            AppRole::SecurityOfficer,
            AppRole::PrivacyReviewer,
            AppRole::AiGovernanceReviewer,
            AppRole::Architect,
            AppRole::Builder,
            AppRole::Auditor,
            AppRole::Admin,
        ],
    )?;

    let request = fetch_intake_request(&state, id).await?;
    let reviews = fetch_reviews(&state, id).await?;
    let evidence = fetch_evidence(&state, id).await?;
    let open_clarifications = fetch_open_clarifications(&state, id).await?;
    let evaluation = classification::evaluate_intake_request(&request);

    Ok(Json(build_assurance(
        &request,
        &reviews,
        &evidence,
        &open_clarifications,
        &evaluation.matrix_version,
        &evaluation.obligations,
    )))
}

fn require_role(principal: &Principal, roles: &[AppRole]) -> ApiResult<()> {
    if principal.has_any_role(roles) {
        Ok(())
    } else {
        Err(ApiError::forbidden(
            "principal does not have the required role",
        ))
    }
}

fn require_assignment_role(principal: &Principal, queue_role: &str) -> ApiResult<()> {
    if principal.has_any_role(&[AppRole::Admin]) || principal_has_queue_role(principal, queue_role)
    {
        Ok(())
    } else {
        Err(ApiError::forbidden(
            "principal cannot act for this queue role",
        ))
    }
}

async fn record_request_created(
    state: &AppState,
    principal: &Principal,
    request: &IntakeRequest,
) -> ApiResult<()> {
    write_audit_event(
        state,
        principal,
        "intake_request.created",
        request.id,
        json!({
            "status": request.status,
            "required_reviews": request.required_reviews,
            "contains_cui": request.contains_cui,
            "contains_pii": request.contains_pii,
            "governance_profile": request.governance_profile
        }),
    )
    .await?;

    record_status_transition_event(
        state,
        principal,
        StatusTransitionRecord {
            intake_request_id: request.id,
            from_status: None,
            to_status: &request.status,
            reason: "Request submitted and routed to required reviews.",
            automatic: true,
            actor_role: principal_primary_role(principal),
        },
    )
    .await
}

fn require_transition_role(
    principal: &Principal,
    request: &IntakeRequest,
    to_status: &IntakeStatus,
) -> ApiResult<&'static str> {
    let allowed_roles = transition_roles(request, to_status)?;

    allowed_roles
        .iter()
        .find(|role| principal.roles.contains(role))
        .map(|role| app_role_name(*role))
        .ok_or_else(|| ApiError::forbidden("principal cannot perform this status transition"))
}

fn transition_roles(
    request: &IntakeRequest,
    to_status: &IntakeStatus,
) -> ApiResult<&'static [AppRole]> {
    if request.status == *to_status {
        return Err(ApiError::bad_request(
            "to_status must be different from the current status",
        ));
    }

    if matches!(request.status, IntakeStatus::Archived) {
        return Err(ApiError::bad_request(
            "archived requests cannot be transitioned",
        ));
    }

    let roles = match (&request.status, to_status) {
        (IntakeStatus::Rejected, IntakeStatus::GovernanceReview) => RESUBMISSION_ROLES,
        (_, IntakeStatus::ApprovedForBuild) if is_review_managed_status(&request.status) => {
            APPROVAL_ROLES
        }
        (IntakeStatus::ApprovedForBuild, IntakeStatus::InDelivery)
        | (IntakeStatus::InDelivery, IntakeStatus::Validating) => DELIVERY_ROLES,
        (IntakeStatus::Validating, IntakeStatus::Released) => RELEASE_ROLES,
        (
            IntakeStatus::GovernanceReview
            | IntakeStatus::SecurityReview
            | IntakeStatus::ArchitectureReview
            | IntakeStatus::ApprovedForBuild,
            IntakeStatus::Rejected,
        )
        | (IntakeStatus::Released | IntakeStatus::Rejected, IntakeStatus::Archived) => ADMIN_ROLES,
        _ => {
            return Err(ApiError::bad_request(format!(
                "transition from {} to {} is not allowed",
                status_label(&request.status),
                status_label(to_status)
            )));
        }
    };

    Ok(roles)
}

fn validate_manual_transition(
    request: &IntakeRequest,
    reviews: &[IntakeReview],
    open_clarifications: &[ClarificationItem],
    to_status: &IntakeStatus,
) -> ApiResult<()> {
    if matches!(
        to_status,
        IntakeStatus::ApprovedForBuild
            | IntakeStatus::InDelivery
            | IntakeStatus::Validating
            | IntakeStatus::Released
    ) {
        ensure_reviews_approved(request, reviews)?;
        ensure_no_open_clarifications(open_clarifications)?;
    }

    Ok(())
}

async fn validate_release_readiness(state: &AppState, request: &IntakeRequest) -> ApiResult<()> {
    let reviews = fetch_reviews(state, request.id).await?;
    let evidence = fetch_evidence(state, request.id).await?;
    let open_clarifications = fetch_open_clarifications(state, request.id).await?;
    let evaluation = classification::evaluate_intake_request(request);
    let assurance = build_assurance(
        request,
        &reviews,
        &evidence,
        &open_clarifications,
        &evaluation.matrix_version,
        &evaluation.obligations,
    );

    if assurance.summary.approved_review_count != assurance.summary.required_review_count {
        return Err(ApiError::bad_request(
            "cannot release until all required reviews are approved",
        ));
    }

    if assurance.summary.high_severity_gap_count > 0 {
        return Err(ApiError::bad_request(format!(
            "cannot release with {} high-severity assurance gap(s)",
            assurance.summary.high_severity_gap_count
        )));
    }

    if assurance.summary.open_clarification_count > 0 {
        return Err(ApiError::bad_request(format!(
            "cannot release with {} open clarification request(s)",
            assurance.summary.open_clarification_count
        )));
    }

    if assurance.summary.complete_obligation_count != assurance.summary.matched_obligation_count {
        return Err(ApiError::bad_request(
            "cannot release until mapped obligation evidence is complete",
        ));
    }

    Ok(())
}

fn ensure_reviews_approved(request: &IntakeRequest, reviews: &[IntakeReview]) -> ApiResult<()> {
    let latest_decisions = latest_review_decisions(reviews);
    let missing_reviews = request
        .required_reviews
        .iter()
        .filter(|review_type| {
            !matches!(
                latest_decisions.get(*review_type),
                Some(ReviewDecision::Approved)
            )
        })
        .map(review_type_label)
        .collect::<Vec<_>>();

    if missing_reviews.is_empty() {
        Ok(())
    } else {
        Err(ApiError::bad_request(format!(
            "cannot move to build until these reviews are approved: {}",
            missing_reviews.join(", ")
        )))
    }
}

fn ensure_no_open_clarifications(open_clarifications: &[ClarificationItem]) -> ApiResult<()> {
    if open_clarifications.is_empty() {
        Ok(())
    } else {
        Err(ApiError::bad_request(format!(
            "cannot move forward with {} open clarification request(s)",
            open_clarifications.len()
        )))
    }
}

fn is_review_managed_status(status: &IntakeStatus) -> bool {
    matches!(
        status,
        IntakeStatus::Submitted
            | IntakeStatus::GovernanceReview
            | IntakeStatus::SecurityReview
            | IntakeStatus::ArchitectureReview
            | IntakeStatus::ApprovedForBuild
            | IntakeStatus::Rejected
    )
}

async fn transition_request_status(
    state: &AppState,
    principal: &Principal,
    request: &IntakeRequest,
    to_status: IntakeStatus,
    reason: &str,
    automatic: bool,
    actor_role: &str,
) -> ApiResult<IntakeRequest> {
    let now = OffsetDateTime::now_utc();
    let from_status = request.status.clone();
    let status_json = serde_json::to_value(&to_status)
        .map_err(|error| ApiError::bad_request(error.to_string()))?;

    let updated_request = sqlx::query_as::<_, IntakeRequestRow>(
        r"
        update intake_requests
        set status = $2,
            updated_at = $3
        where id = $1
        returning *
        ",
    )
    .bind(request.id)
    .bind(status_json)
    .bind(now)
    .fetch_one(&state.pool)
    .await?
    .try_into()?;

    record_status_transition_event(
        state,
        principal,
        StatusTransitionRecord {
            intake_request_id: request.id,
            from_status: Some(&from_status),
            to_status: &to_status,
            reason,
            automatic,
            actor_role,
        },
    )
    .await?;

    write_audit_event(
        state,
        principal,
        "intake_request.status_transitioned",
        request.id,
        json!({
            "from_status": from_status,
            "to_status": to_status,
            "reason": reason,
            "automatic": automatic,
            "actor_role": actor_role
        }),
    )
    .await?;

    Ok(updated_request)
}

async fn record_status_transition_event(
    state: &AppState,
    principal: &Principal,
    record: StatusTransitionRecord<'_>,
) -> ApiResult<()> {
    let from_status_json = record
        .from_status
        .map(serde_json::to_value)
        .transpose()
        .map_err(|error| ApiError::bad_request(error.to_string()))?;
    let to_status_json = serde_json::to_value(record.to_status)
        .map_err(|error| ApiError::bad_request(error.to_string()))?;

    sqlx::query(
        r"
        insert into status_transition_events (
            id,
            intake_request_id,
            from_status,
            to_status,
            transitioned_by,
            actor_role,
            reason,
            automatic,
            created_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        ",
    )
    .bind(Uuid::new_v4())
    .bind(record.intake_request_id)
    .bind(from_status_json)
    .bind(to_status_json)
    .bind(&principal.subject)
    .bind(record.actor_role)
    .bind(record.reason.trim())
    .bind(record.automatic)
    .bind(OffsetDateTime::now_utc())
    .execute(&state.pool)
    .await?;

    Ok(())
}

fn principal_primary_role(principal: &Principal) -> &'static str {
    principal
        .roles
        .first()
        .map_or("unknown", |role| app_role_name(*role))
}

fn clean_optional(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

fn require_review_role(
    principal: &Principal,
    review_type: &RequiredReview,
) -> ApiResult<&'static str> {
    let allowed_roles = match review_type {
        RequiredReview::DataOwner => &[AppRole::DataOwner, AppRole::Admin][..],
        RequiredReview::DataSteward => &[AppRole::DataSteward, AppRole::Admin],
        RequiredReview::Security => &[AppRole::SecurityOfficer, AppRole::Admin],
        RequiredReview::Privacy => &[AppRole::PrivacyReviewer, AppRole::Admin],
        RequiredReview::Architecture => &[AppRole::Architect, AppRole::Admin],
        RequiredReview::AiGovernance => &[AppRole::AiGovernanceReviewer, AppRole::Admin],
    };

    if !principal.has_any_role(allowed_roles) {
        return Err(ApiError::forbidden(
            "principal does not have the required reviewer role",
        ));
    }

    allowed_roles
        .iter()
        .find(|role| principal.roles.contains(role))
        .map(|role| app_role_name(*role))
        .ok_or_else(|| ApiError::forbidden("principal does not have the required reviewer role"))
}

fn app_role_name(role: AppRole) -> &'static str {
    match role {
        AppRole::Requester => "requester",
        AppRole::DataOwner => "data_owner",
        AppRole::DataSteward => "data_steward",
        AppRole::SecurityOfficer => "security_officer",
        AppRole::PrivacyReviewer => "privacy_reviewer",
        AppRole::AiGovernanceReviewer => "ai_governance_reviewer",
        AppRole::Architect => "architect",
        AppRole::Builder => "builder",
        AppRole::Auditor => "auditor",
        AppRole::Admin => "admin",
    }
}

fn derive_status(
    required_reviews: &[RequiredReview],
    reviews: &[IntakeReview],
    open_clarifications: &[ClarificationItem],
) -> IntakeStatus {
    let latest_decisions = latest_review_decisions(reviews);

    if latest_decisions
        .values()
        .any(|decision| matches!(decision, ReviewDecision::Rejected))
    {
        return IntakeStatus::Rejected;
    }

    if latest_decisions
        .values()
        .any(|decision| matches!(decision, ReviewDecision::NeedsChanges))
    {
        return IntakeStatus::GovernanceReview;
    }

    if !open_clarifications.is_empty() {
        return IntakeStatus::GovernanceReview;
    }

    let pending_reviews = required_reviews
        .iter()
        .filter(|review| {
            !matches!(
                latest_decisions.get(*review),
                Some(ReviewDecision::Approved)
            )
        })
        .collect::<Vec<_>>();

    if pending_reviews.is_empty() {
        return IntakeStatus::ApprovedForBuild;
    }

    if pending_reviews
        .iter()
        .any(|review| matches!(review, RequiredReview::Security))
    {
        return IntakeStatus::SecurityReview;
    }

    if pending_reviews.iter().any(|review| {
        matches!(
            review,
            RequiredReview::DataOwner
                | RequiredReview::DataSteward
                | RequiredReview::Privacy
                | RequiredReview::AiGovernance
        )
    }) {
        return IntakeStatus::GovernanceReview;
    }

    IntakeStatus::ArchitectureReview
}

fn latest_review_decisions(reviews: &[IntakeReview]) -> HashMap<RequiredReview, ReviewDecision> {
    let mut latest_decisions = HashMap::new();

    for review in reviews {
        latest_decisions
            .entry(review.review_type.clone())
            .or_insert_with(|| review.decision.clone());
    }

    latest_decisions
}

fn queue_items_for_request(
    request: &IntakeRequest,
    reviews: &[IntakeReview],
    assignments: &[WorkflowAssignment],
    open_clarifications: &[ClarificationItem],
    now: OffsetDateTime,
) -> Vec<WorkflowQueueItem> {
    let mut items = match request.status {
        IntakeStatus::Rejected => vec![status_queue_item(
            request,
            assignments,
            now,
            QueueItemSpec::status(
                "requester",
                "resubmit",
                "Request is rejected and needs resubmission or administrative closure.",
                request.updated_at,
                48,
            ),
        )],
        IntakeStatus::ApprovedForBuild => vec![status_queue_item(
            request,
            assignments,
            now,
            QueueItemSpec::status(
                "builder",
                "start_delivery",
                "Request is approved and ready for implementation handoff.",
                request.updated_at,
                24,
            ),
        )],
        IntakeStatus::InDelivery => vec![status_queue_item(
            request,
            assignments,
            now,
            QueueItemSpec::status(
                "builder",
                "move_to_validation",
                "Implementation is in progress and needs validation handoff when complete.",
                request.updated_at,
                120,
            ),
        )],
        IntakeStatus::Validating => release_queue_items(request, assignments, now),
        IntakeStatus::Released | IntakeStatus::Archived => Vec::new(),
        _ => review_queue_items(request, reviews, assignments, now),
    };

    if !matches!(
        request.status,
        IntakeStatus::Released | IntakeStatus::Archived
    ) {
        items.extend(clarification_queue_items(
            request,
            assignments,
            open_clarifications,
            now,
        ));
    }

    items
}

fn review_queue_items(
    request: &IntakeRequest,
    reviews: &[IntakeReview],
    assignments: &[WorkflowAssignment],
    now: OffsetDateTime,
) -> Vec<WorkflowQueueItem> {
    let pending_reviews = pending_reviews(request, reviews);

    pending_reviews
        .iter()
        .map(|review_type| {
            status_queue_item(
                request,
                assignments,
                now,
                QueueItemSpec::review(
                    review_queue_role(review_type),
                    "review",
                    &format!("{} review is pending.", review_type_label(review_type)),
                    review_anchor(request, reviews, review_type),
                    review_sla_hours(review_type),
                    review_type.clone(),
                    pending_reviews.clone(),
                ),
            )
        })
        .collect()
}

fn release_queue_items(
    request: &IntakeRequest,
    assignments: &[WorkflowAssignment],
    now: OffsetDateTime,
) -> Vec<WorkflowQueueItem> {
    let mut items = vec![status_queue_item(
        request,
        assignments,
        now,
        QueueItemSpec::status(
            "architect",
            "release_check",
            "Request is validating and needs final release readiness confirmation.",
            request.updated_at,
            72,
        ),
    )];

    if request.contains_cui || request.contains_pii {
        items.push(status_queue_item(
            request,
            assignments,
            now,
            QueueItemSpec::status(
                "security_officer",
                "release_check",
                "Sensitive-data request is validating and needs security release confirmation.",
                request.updated_at,
                72,
            ),
        ));
    }

    items
}

fn clarification_queue_items(
    request: &IntakeRequest,
    assignments: &[WorkflowAssignment],
    open_clarifications: &[ClarificationItem],
    now: OffsetDateTime,
) -> Vec<WorkflowQueueItem> {
    if open_clarifications.is_empty() {
        return Vec::new();
    }

    let anchor = open_clarifications
        .iter()
        .map(|clarification| clarification.created_at)
        .min()
        .unwrap_or(request.updated_at);
    let count = open_clarifications.len();
    let reason = if count == 1 {
        "1 open clarification request needs a response before the workflow can move forward."
            .to_owned()
    } else {
        format!(
            "{count} open clarification requests need a response before the workflow can move forward."
        )
    };

    vec![status_queue_item(
        request,
        assignments,
        now,
        QueueItemSpec::clarification(
            "requester",
            "answer_clarification",
            &reason,
            anchor,
            24,
            count,
        ),
    )]
}

fn pending_reviews(request: &IntakeRequest, reviews: &[IntakeReview]) -> Vec<RequiredReview> {
    let latest_decisions = latest_review_decisions(reviews);

    request
        .required_reviews
        .iter()
        .filter(|review_type| {
            !matches!(
                latest_decisions.get(*review_type),
                Some(ReviewDecision::Approved)
            )
        })
        .cloned()
        .collect()
}

fn active_assignment_for_scope<'a>(
    assignments: &'a [WorkflowAssignment],
    queue_role: &str,
    queue_action: &str,
    review_type: Option<&RequiredReview>,
) -> Option<&'a WorkflowAssignment> {
    assignments.iter().find(|assignment| {
        assignment.active
            && assignment.queue_role == queue_role
            && assignment.queue_action == queue_action
            && assignment.review_type.as_ref() == review_type
    })
}

fn assignment_scope_from_payload(payload: &WorkflowAssignmentCreate) -> AssignmentScope {
    AssignmentScope {
        queue_role: payload.queue_role.trim().to_owned(),
        queue_action: payload.queue_action.trim().to_owned(),
        review_type: payload.pending_review.clone(),
    }
}

fn clarification_scope_from_payload(payload: &ClarificationCreate) -> AssignmentScope {
    AssignmentScope {
        queue_role: payload.queue_role.trim().to_owned(),
        queue_action: payload.queue_action.trim().to_owned(),
        review_type: payload.pending_review.clone(),
    }
}

fn queue_item_matches_scope(item: &WorkflowQueueItem, scope: &AssignmentScope) -> bool {
    item.queue_role == scope.queue_role
        && item.queue_action == scope.queue_action
        && item.pending_review == scope.review_type
}

fn status_queue_item(
    request: &IntakeRequest,
    assignments: &[WorkflowAssignment],
    now: OffsetDateTime,
    spec: QueueItemSpec<'_>,
) -> WorkflowQueueItem {
    let due_at = spec.anchor + Duration::hours(spec.sla_hours);
    let assignment = active_assignment_for_scope(
        assignments,
        spec.queue_role,
        spec.queue_action,
        spec.pending_review.as_ref(),
    );

    WorkflowQueueItem {
        request_id: request.id,
        title: request.title.clone(),
        summary: request.summary.clone(),
        request_kind: request.request_kind.clone(),
        status: request.status.clone(),
        queue_role: spec.queue_role.to_owned(),
        queue_action: spec.queue_action.to_owned(),
        queue_reason: spec.queue_reason.to_owned(),
        pending_review: spec.pending_review,
        pending_reviews: spec.pending_reviews,
        sla_hours: spec.sla_hours,
        age_hours: (now - spec.anchor).whole_hours().max(0),
        due_at,
        sla_status: sla_status(now, due_at),
        assignment_id: assignment.map(|assignment| assignment.id),
        assignee_subject: assignment.map(|assignment| assignment.assignee_subject.clone()),
        assignee_email: assignment.and_then(|assignment| assignment.assignee_email.clone()),
        assignment_note: assignment.and_then(|assignment| assignment.note.clone()),
        open_clarification_count: spec.open_clarification_count,
    }
}

struct QueueItemSpec<'a> {
    queue_role: &'a str,
    queue_action: &'a str,
    queue_reason: &'a str,
    anchor: OffsetDateTime,
    sla_hours: i64,
    pending_review: Option<RequiredReview>,
    pending_reviews: Vec<RequiredReview>,
    open_clarification_count: usize,
}

impl<'a> QueueItemSpec<'a> {
    fn status(
        queue_role: &'a str,
        queue_action: &'a str,
        queue_reason: &'a str,
        anchor: OffsetDateTime,
        sla_hours: i64,
    ) -> Self {
        Self {
            queue_role,
            queue_action,
            queue_reason,
            anchor,
            sla_hours,
            pending_review: None,
            pending_reviews: Vec::new(),
            open_clarification_count: 0,
        }
    }

    fn review(
        queue_role: &'a str,
        queue_action: &'a str,
        queue_reason: &'a str,
        anchor: OffsetDateTime,
        sla_hours: i64,
        pending_review: RequiredReview,
        pending_reviews: Vec<RequiredReview>,
    ) -> Self {
        Self {
            queue_role,
            queue_action,
            queue_reason,
            anchor,
            sla_hours,
            pending_review: Some(pending_review),
            pending_reviews,
            open_clarification_count: 0,
        }
    }

    fn clarification(
        queue_role: &'a str,
        queue_action: &'a str,
        queue_reason: &'a str,
        anchor: OffsetDateTime,
        sla_hours: i64,
        open_clarification_count: usize,
    ) -> Self {
        Self {
            queue_role,
            queue_action,
            queue_reason,
            anchor,
            sla_hours,
            pending_review: None,
            pending_reviews: Vec::new(),
            open_clarification_count,
        }
    }
}

fn review_anchor(
    request: &IntakeRequest,
    reviews: &[IntakeReview],
    review_type: &RequiredReview,
) -> OffsetDateTime {
    reviews
        .iter()
        .find(|review| review.review_type == *review_type)
        .map_or(request.created_at, |review| review.created_at)
}

fn review_queue_role(review_type: &RequiredReview) -> &'static str {
    match review_type {
        RequiredReview::DataOwner => "data_owner",
        RequiredReview::DataSteward => "data_steward",
        RequiredReview::Security => "security_officer",
        RequiredReview::Privacy => "privacy_reviewer",
        RequiredReview::Architecture => "architect",
        RequiredReview::AiGovernance => "ai_governance_reviewer",
    }
}

fn review_sla_hours(review_type: &RequiredReview) -> i64 {
    match review_type {
        RequiredReview::Security | RequiredReview::Privacy | RequiredReview::AiGovernance => 72,
        RequiredReview::DataOwner | RequiredReview::DataSteward | RequiredReview::Architecture => {
            48
        }
    }
}

fn sla_status(now: OffsetDateTime, due_at: OffsetDateTime) -> SlaStatus {
    if now >= due_at {
        SlaStatus::Overdue
    } else if due_at - now <= Duration::hours(12) {
        SlaStatus::DueSoon
    } else {
        SlaStatus::OnTrack
    }
}

fn workflow_queue_summary(items: &[WorkflowQueueItem]) -> WorkflowQueueSummary {
    WorkflowQueueSummary {
        total: items.len(),
        overdue: items
            .iter()
            .filter(|item| item.sla_status == SlaStatus::Overdue)
            .count(),
        due_soon: items
            .iter()
            .filter(|item| item.sla_status == SlaStatus::DueSoon)
            .count(),
        on_track: items
            .iter()
            .filter(|item| item.sla_status == SlaStatus::OnTrack)
            .count(),
    }
}

fn principal_has_queue_role(principal: &Principal, queue_role: &str) -> bool {
    principal
        .roles
        .iter()
        .any(|role| app_role_name(*role) == queue_role)
}

fn sla_sort_key(status: SlaStatus) -> u8 {
    match status {
        SlaStatus::Overdue => 0,
        SlaStatus::DueSoon => 1,
        SlaStatus::OnTrack => 2,
    }
}

async fn fetch_recent_intake_requests(state: &AppState) -> ApiResult<Vec<IntakeRequest>> {
    let rows = sqlx::query_as::<_, IntakeRequestRow>(
        r"
        select *
        from intake_requests
        order by created_at desc
        limit 100
        ",
    )
    .fetch_all(&state.pool)
    .await?;

    rows.into_iter()
        .map(TryInto::try_into)
        .collect::<ApiResult<Vec<_>>>()
}

async fn fetch_intake_request(state: &AppState, id: Uuid) -> ApiResult<IntakeRequest> {
    let row = sqlx::query_as::<_, IntakeRequestRow>(
        r"
        select *
        from intake_requests
        where id = $1
        ",
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| ApiError::not_found("intake request not found"))?;

    row.try_into()
}

async fn fetch_reviews(state: &AppState, id: Uuid) -> ApiResult<Vec<IntakeReview>> {
    let rows = sqlx::query_as::<_, IntakeReviewRow>(
        r"
        select *
        from intake_reviews
        where intake_request_id = $1
        order by created_at desc
        ",
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?;

    rows.into_iter()
        .map(TryInto::try_into)
        .collect::<ApiResult<Vec<_>>>()
}

async fn fetch_evidence(state: &AppState, id: Uuid) -> ApiResult<Vec<EvidenceItem>> {
    let rows = sqlx::query_as::<_, EvidenceItemRow>(
        r"
        select *
        from evidence_items
        where intake_request_id = $1
        order by created_at desc
        ",
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?;

    rows.into_iter()
        .map(TryInto::try_into)
        .collect::<ApiResult<Vec<_>>>()
}

async fn fetch_status_transitions(
    state: &AppState,
    id: Uuid,
) -> ApiResult<Vec<StatusTransitionEvent>> {
    let rows = sqlx::query_as::<_, StatusTransitionEventRow>(
        r"
        select *
        from status_transition_events
        where intake_request_id = $1
        order by created_at desc
        ",
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?;

    rows.into_iter()
        .map(TryInto::try_into)
        .collect::<ApiResult<Vec<_>>>()
}

async fn create_workflow_assignment(
    state: &AppState,
    principal: &Principal,
    intake_request_id: Uuid,
    payload: &WorkflowAssignmentCreate,
    scope: &AssignmentScope,
) -> ApiResult<WorkflowAssignment> {
    let now = OffsetDateTime::now_utc();
    let review_type_json = scope
        .review_type
        .as_ref()
        .map(serde_json::to_value)
        .transpose()
        .map_err(|error| ApiError::bad_request(error.to_string()))?;
    let assignee_email = clean_optional(payload.assignee_email.as_deref());
    let note = clean_optional(payload.note.as_deref());

    sqlx::query(
        r"
        update workflow_assignments
        set active = false,
            updated_at = $5
        where intake_request_id = $1
          and queue_role = $2
          and queue_action = $3
          and active is true
          and (
            (review_type is null and $4::jsonb is null)
            or review_type = $4::jsonb
          )
        ",
    )
    .bind(intake_request_id)
    .bind(&scope.queue_role)
    .bind(&scope.queue_action)
    .bind(&review_type_json)
    .bind(now)
    .execute(&state.pool)
    .await?;

    sqlx::query_as::<_, WorkflowAssignmentRow>(
        r"
        insert into workflow_assignments (
            id,
            intake_request_id,
            queue_role,
            queue_action,
            review_type,
            assignee_subject,
            assignee_email,
            assigned_by,
            note,
            active,
            created_at,
            updated_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, true, $10, $10)
        returning *
        ",
    )
    .bind(Uuid::new_v4())
    .bind(intake_request_id)
    .bind(&scope.queue_role)
    .bind(&scope.queue_action)
    .bind(&review_type_json)
    .bind(payload.assignee_subject.trim())
    .bind(&assignee_email)
    .bind(&principal.subject)
    .bind(&note)
    .bind(now)
    .fetch_one(&state.pool)
    .await?
    .try_into()
}

async fn fetch_active_assignments(
    state: &AppState,
    id: Uuid,
) -> ApiResult<Vec<WorkflowAssignment>> {
    let rows = sqlx::query_as::<_, WorkflowAssignmentRow>(
        r"
        select *
        from workflow_assignments
        where intake_request_id = $1
          and active is true
        order by updated_at desc
        ",
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?;

    rows.into_iter()
        .map(TryInto::try_into)
        .collect::<ApiResult<Vec<_>>>()
}

async fn fetch_assignments(state: &AppState, id: Uuid) -> ApiResult<Vec<WorkflowAssignment>> {
    let rows = sqlx::query_as::<_, WorkflowAssignmentRow>(
        r"
        select *
        from workflow_assignments
        where intake_request_id = $1
        order by updated_at desc
        ",
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?;

    rows.into_iter()
        .map(TryInto::try_into)
        .collect::<ApiResult<Vec<_>>>()
}

async fn create_clarification_item(
    state: &AppState,
    principal: &Principal,
    intake_request_id: Uuid,
    payload: &ClarificationCreate,
    scope: &AssignmentScope,
) -> ApiResult<ClarificationItem> {
    let now = OffsetDateTime::now_utc();
    let review_type_json = scope
        .review_type
        .as_ref()
        .map(serde_json::to_value)
        .transpose()
        .map_err(|error| ApiError::bad_request(error.to_string()))?;
    let status_json = serde_json::to_value(ClarificationStatus::Open)
        .map_err(|error| ApiError::bad_request(error.to_string()))?;

    sqlx::query_as::<_, ClarificationItemRow>(
        r"
        insert into workflow_clarifications (
            id,
            intake_request_id,
            queue_role,
            queue_action,
            review_type,
            question,
            requested_by,
            requested_role,
            status,
            created_at,
            updated_at
        )
        values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $10)
        returning *
        ",
    )
    .bind(Uuid::new_v4())
    .bind(intake_request_id)
    .bind(&scope.queue_role)
    .bind(&scope.queue_action)
    .bind(&review_type_json)
    .bind(payload.question.trim())
    .bind(&principal.subject)
    .bind(&scope.queue_role)
    .bind(status_json)
    .bind(now)
    .fetch_one(&state.pool)
    .await?
    .try_into()
}

async fn respond_clarification_item(
    state: &AppState,
    principal: &Principal,
    intake_request_id: Uuid,
    clarification_id: Uuid,
    payload: &ClarificationResponseCreate,
) -> ApiResult<ClarificationItem> {
    let now = OffsetDateTime::now_utc();
    let open_status = serde_json::to_value(ClarificationStatus::Open)
        .map_err(|error| ApiError::bad_request(error.to_string()))?;
    let resolved_status = serde_json::to_value(ClarificationStatus::Resolved)
        .map_err(|error| ApiError::bad_request(error.to_string()))?;

    let row = sqlx::query_as::<_, ClarificationItemRow>(
        r"
        update workflow_clarifications
        set response = $4,
            response_by = $5,
            status = $6,
            updated_at = $7
        where id = $1
          and intake_request_id = $2
          and status = $3::jsonb
        returning *
        ",
    )
    .bind(clarification_id)
    .bind(intake_request_id)
    .bind(open_status)
    .bind(payload.response.trim())
    .bind(&principal.subject)
    .bind(resolved_status)
    .bind(now)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| ApiError::not_found("open clarification not found"))?;

    row.try_into()
}

async fn fetch_clarifications(state: &AppState, id: Uuid) -> ApiResult<Vec<ClarificationItem>> {
    let rows = sqlx::query_as::<_, ClarificationItemRow>(
        r"
        select *
        from workflow_clarifications
        where intake_request_id = $1
        order by created_at desc
        ",
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?;

    rows.into_iter()
        .map(TryInto::try_into)
        .collect::<ApiResult<Vec<_>>>()
}

async fn fetch_open_clarifications(
    state: &AppState,
    id: Uuid,
) -> ApiResult<Vec<ClarificationItem>> {
    let open_status = serde_json::to_value(ClarificationStatus::Open)
        .map_err(|error| ApiError::bad_request(error.to_string()))?;
    let rows = sqlx::query_as::<_, ClarificationItemRow>(
        r"
        select *
        from workflow_clarifications
        where intake_request_id = $1
          and status = $2::jsonb
        order by created_at asc
        ",
    )
    .bind(id)
    .bind(open_status)
    .fetch_all(&state.pool)
    .await?;

    rows.into_iter()
        .map(TryInto::try_into)
        .collect::<ApiResult<Vec<_>>>()
}

async fn write_audit_event(
    state: &AppState,
    principal: &Principal,
    event_type: &str,
    entity_id: Uuid,
    details: serde_json::Value,
) -> ApiResult<()> {
    sqlx::query(
        r"
        insert into audit_events (
            id,
            actor_subject,
            event_type,
            entity_type,
            entity_id,
            details,
            created_at
        )
        values ($1, $2, $3, 'intake_request', $4, $5, $6)
        ",
    )
    .bind(Uuid::new_v4())
    .bind(&principal.subject)
    .bind(event_type)
    .bind(entity_id)
    .bind(details)
    .bind(OffsetDateTime::now_utc())
    .execute(&state.pool)
    .await?;

    Ok(())
}

fn build_assurance(
    request: &IntakeRequest,
    reviews: &[IntakeReview],
    evidence: &[EvidenceItem],
    open_clarifications: &[ClarificationItem],
    matrix_version: &str,
    obligations: &[MatchedObligation],
) -> AssuranceAssessment {
    let review_assessments = request
        .required_reviews
        .iter()
        .map(|review_type| review_assurance(review_type, reviews))
        .collect::<Vec<_>>();
    let approved_review_count = review_assessments
        .iter()
        .filter(|review| matches!(review.decision, Some(ReviewDecision::Approved)))
        .count();
    let obligation_assessments = obligations
        .iter()
        .map(|obligation| obligation_assurance(obligation, evidence))
        .collect::<Vec<_>>();
    let obligations_with_evidence = obligation_assessments
        .iter()
        .filter(|obligation| obligation.mapped_evidence_count > 0)
        .count();
    let complete_obligation_count = obligation_assessments
        .iter()
        .filter(|obligation| matches!(obligation.status, EvidenceCoverageStatus::Complete))
        .count();

    let mut gaps = input_gaps(request);
    gaps.extend(clarification_gaps(open_clarifications));
    gaps.extend(review_gaps(&review_assessments));
    gaps.extend(obligation_gaps(&obligation_assessments));

    let high_severity_gap_count = gaps.iter().filter(|gap| gap.severity == "high").count();
    let confidence_status = confidence_status(
        &review_assessments,
        &obligation_assessments,
        request,
        evidence,
        open_clarifications,
    );
    let confidence_score = confidence_score(
        !input_gaps(request).is_empty(),
        open_clarifications.len(),
        approved_review_count,
        review_assessments.len(),
        complete_obligation_count,
        obligation_assessments.len(),
        high_severity_gap_count,
    );

    AssuranceAssessment {
        request_id: request.id,
        matrix_version: matrix_version.to_owned(),
        confidence_status,
        confidence_score,
        summary: AssuranceSummary {
            required_review_count: review_assessments.len(),
            approved_review_count,
            matched_obligation_count: obligation_assessments.len(),
            obligations_with_evidence,
            complete_obligation_count,
            evidence_item_count: evidence.len(),
            high_severity_gap_count,
            open_clarification_count: open_clarifications.len(),
        },
        reviews: review_assessments,
        obligations: obligation_assessments,
        gaps,
        notice: "Assurance indicates evidence and workflow readiness for mapped obligations. It is not a legal determination, CMMC certification, or substitute for authorized assessment.",
    }
}

fn review_assurance(review_type: &RequiredReview, reviews: &[IntakeReview]) -> ReviewAssurance {
    let latest = reviews
        .iter()
        .find(|review| review.review_type == *review_type);

    ReviewAssurance {
        review_type: review_type.clone(),
        decision: latest.map(|review| review.decision.clone()),
        reviewer_subject: latest.map(|review| review.reviewer_subject.clone()),
        reviewer_role: latest.map(|review| review.reviewer_role.clone()),
    }
}

fn obligation_assurance(
    obligation: &MatchedObligation,
    evidence: &[EvidenceItem],
) -> ObligationAssurance {
    let mapped_evidence_count = evidence
        .iter()
        .filter(|item| evidence_matches_obligation(item, obligation))
        .count();
    let required_evidence_count = obligation.evidence.len();
    let status = match mapped_evidence_count {
        0 => EvidenceCoverageStatus::Missing,
        count if count < required_evidence_count => EvidenceCoverageStatus::Partial,
        _ => EvidenceCoverageStatus::Complete,
    };
    let missing_evidence = match status {
        EvidenceCoverageStatus::Complete => Vec::new(),
        EvidenceCoverageStatus::Missing => obligation.evidence.clone(),
        EvidenceCoverageStatus::Partial => vec![format!(
            "{} additional mapped evidence item(s) recommended",
            required_evidence_count.saturating_sub(mapped_evidence_count)
        )],
    };

    ObligationAssurance {
        obligation_id: obligation.id.clone(),
        title: obligation.title.clone(),
        severity: obligation.severity.clone(),
        status,
        mapped_evidence_count,
        required_evidence_count,
        missing_evidence,
        control_mappings: obligation.control_mappings.clone(),
    }
}

fn evidence_matches_obligation(item: &EvidenceItem, obligation: &MatchedObligation) -> bool {
    item.obligation_id.as_deref() == Some(obligation.id.as_str())
        || item.control_mapping.as_deref().is_some_and(|mapping| {
            let mapping = mapping.to_lowercase();
            obligation.control_mappings.iter().any(|control| {
                let control = control.to_lowercase();
                mapping.contains(&control) || control.contains(&mapping)
            })
        })
}

fn input_gaps(request: &IntakeRequest) -> Vec<AssuranceGap> {
    let mut gaps = Vec::new();

    if request.contains_cui && request.governance_profile.cui_categories.is_empty() {
        gaps.push(AssuranceGap {
            severity: "high".to_owned(),
            obligation_id: None,
            message: "CUI is flagged, but no CUI category or subcategory is recorded.".to_owned(),
            recommended_action: "Add the CUI category or subcategory from contract markings, agency guidance, or the CUI Registry.".to_owned(),
        });
    }

    if request.contains_pii && request.governance_profile.state_jurisdictions.is_empty() {
        gaps.push(AssuranceGap {
            severity: "high".to_owned(),
            obligation_id: None,
            message: "PII is flagged, but no state or territory jurisdiction is recorded.".to_owned(),
            recommended_action: "Select US-ALL or the applicable state and territory jurisdictions before privacy review.".to_owned(),
        });
    }

    if request.contains_cui
        && request
            .governance_profile
            .data_residency_requirement
            .as_deref()
            .unwrap_or_default()
            .trim()
            .is_empty()
    {
        gaps.push(AssuranceGap {
            severity: "medium".to_owned(),
            obligation_id: None,
            message: "CUI is flagged, but no data residency requirement is recorded.".to_owned(),
            recommended_action: "Document the approved storage and processing boundary for CUI."
                .to_owned(),
        });
    }

    gaps
}

fn review_gaps(reviews: &[ReviewAssurance]) -> Vec<AssuranceGap> {
    reviews
        .iter()
        .filter(|review| !matches!(review.decision, Some(ReviewDecision::Approved)))
        .map(|review| AssuranceGap {
            severity: if matches!(review.review_type, RequiredReview::Security) {
                "high"
            } else {
                "medium"
            }
            .to_owned(),
            obligation_id: None,
            message: format!(
                "{} review is not approved.",
                review_type_label(&review.review_type)
            ),
            recommended_action: "Record the required reviewer decision and comments.".to_owned(),
        })
        .collect()
}

fn clarification_gaps(open_clarifications: &[ClarificationItem]) -> Vec<AssuranceGap> {
    if open_clarifications.is_empty() {
        return Vec::new();
    }

    vec![AssuranceGap {
        severity: "medium".to_owned(),
        obligation_id: None,
        message: format!(
            "{} clarification request(s) are open.",
            open_clarifications.len()
        ),
        recommended_action:
            "Answer open clarification requests before moving the work package forward.".to_owned(),
    }]
}

fn obligation_gaps(obligations: &[ObligationAssurance]) -> Vec<AssuranceGap> {
    obligations
        .iter()
        .filter(|obligation| !matches!(obligation.status, EvidenceCoverageStatus::Complete))
        .map(|obligation| AssuranceGap {
            severity: obligation.severity.clone(),
            obligation_id: Some(obligation.obligation_id.clone()),
            message: format!(
                "{} evidence coverage is {}.",
                obligation.title,
                evidence_status_label(obligation.status)
            ),
            recommended_action:
                "Attach or map evidence to this obligation before treating it as assessment-ready."
                    .to_owned(),
        })
        .collect()
}

fn confidence_status(
    reviews: &[ReviewAssurance],
    obligations: &[ObligationAssurance],
    request: &IntakeRequest,
    evidence: &[EvidenceItem],
    open_clarifications: &[ClarificationItem],
) -> ConfidenceStatus {
    if !open_clarifications.is_empty() {
        return ConfidenceStatus::ReviewRouted;
    }

    let all_reviews_approved = reviews
        .iter()
        .all(|review| matches!(review.decision, Some(ReviewDecision::Approved)));
    let owner_approved = reviews.iter().any(|review| {
        matches!(review.review_type, RequiredReview::DataOwner)
            && matches!(review.decision, Some(ReviewDecision::Approved))
    });
    let evidence_complete = !evidence.is_empty()
        && obligations
            .iter()
            .all(|obligation| matches!(obligation.status, EvidenceCoverageStatus::Complete));

    if all_reviews_approved && evidence_complete {
        ConfidenceStatus::ControlVerified
    } else if owner_approved {
        ConfidenceStatus::ApprovedByOwner
    } else if evidence_complete {
        ConfidenceStatus::EvidenceAttached
    } else if !request.required_reviews.is_empty() {
        ConfidenceStatus::ReviewRouted
    } else {
        ConfidenceStatus::InputsCaptured
    }
}

fn confidence_score(
    has_input_gaps: bool,
    open_clarification_count: usize,
    approved_review_count: usize,
    required_review_count: usize,
    complete_obligation_count: usize,
    matched_obligation_count: usize,
    high_severity_gap_count: usize,
) -> u8 {
    let input_score = if has_input_gaps { 10 } else { 20 };
    let routing_score = if open_clarification_count == 0 { 10 } else { 0 };
    let review_score = weighted_score(approved_review_count, required_review_count, 25);
    let evidence_score = weighted_score(complete_obligation_count, matched_obligation_count, 35);
    let risk_score = if high_severity_gap_count == 0 { 10 } else { 0 };

    input_score + routing_score + review_score + evidence_score + risk_score
}

fn weighted_score(done: usize, total: usize, max_score: u8) -> u8 {
    if total == 0 {
        return max_score;
    }

    let capped_done = done.min(total);
    let score = (capped_done * usize::from(max_score)) / total;
    u8::try_from(score).unwrap_or(max_score)
}

fn review_type_label(review_type: &RequiredReview) -> &'static str {
    match review_type {
        RequiredReview::DataOwner => "Data owner",
        RequiredReview::DataSteward => "Data steward",
        RequiredReview::Security => "Security",
        RequiredReview::Privacy => "Privacy",
        RequiredReview::Architecture => "Architecture",
        RequiredReview::AiGovernance => "AI governance",
    }
}

fn review_decision_label(decision: &ReviewDecision) -> &'static str {
    match decision {
        ReviewDecision::Approved => "approved",
        ReviewDecision::Rejected => "rejected",
        ReviewDecision::NeedsChanges => "needs changes",
    }
}

fn status_label(status: &IntakeStatus) -> &'static str {
    match status {
        IntakeStatus::Submitted => "submitted",
        IntakeStatus::GovernanceReview => "governance_review",
        IntakeStatus::SecurityReview => "security_review",
        IntakeStatus::ArchitectureReview => "architecture_review",
        IntakeStatus::ApprovedForBuild => "approved_for_build",
        IntakeStatus::InDelivery => "in_delivery",
        IntakeStatus::Validating => "validating",
        IntakeStatus::Released => "released",
        IntakeStatus::Rejected => "rejected",
        IntakeStatus::Archived => "archived",
    }
}

fn evidence_status_label(status: EvidenceCoverageStatus) -> &'static str {
    match status {
        EvidenceCoverageStatus::Missing => "missing",
        EvidenceCoverageStatus::Partial => "partial",
        EvidenceCoverageStatus::Complete => "complete",
    }
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct AssuranceAssessment {
    pub request_id: Uuid,
    pub matrix_version: String,
    pub confidence_status: ConfidenceStatus,
    pub confidence_score: u8,
    pub summary: AssuranceSummary,
    pub reviews: Vec<ReviewAssurance>,
    pub obligations: Vec<ObligationAssurance>,
    pub gaps: Vec<AssuranceGap>,
    pub notice: &'static str,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct AssuranceSummary {
    pub required_review_count: usize,
    pub approved_review_count: usize,
    pub matched_obligation_count: usize,
    pub obligations_with_evidence: usize,
    pub complete_obligation_count: usize,
    pub evidence_item_count: usize,
    pub high_severity_gap_count: usize,
    pub open_clarification_count: usize,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct ReviewAssurance {
    pub review_type: RequiredReview,
    pub decision: Option<ReviewDecision>,
    pub reviewer_subject: Option<String>,
    pub reviewer_role: Option<String>,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct ObligationAssurance {
    pub obligation_id: String,
    pub title: String,
    pub severity: String,
    pub status: EvidenceCoverageStatus,
    pub mapped_evidence_count: usize,
    pub required_evidence_count: usize,
    pub missing_evidence: Vec<String>,
    pub control_mappings: Vec<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceCoverageStatus {
    Missing,
    Partial,
    Complete,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct AssuranceGap {
    pub severity: String,
    pub obligation_id: Option<String>,
    pub message: String,
    pub recommended_action: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfidenceStatus {
    InputsCaptured,
    ReviewRouted,
    EvidenceAttached,
    ApprovedByOwner,
    ControlVerified,
}

#[derive(Debug, sqlx::FromRow)]
struct IntakeReviewRow {
    id: Uuid,
    intake_request_id: Uuid,
    review_type: serde_json::Value,
    decision: serde_json::Value,
    reviewer_subject: String,
    reviewer_role: String,
    comment: Option<String>,
    created_at: OffsetDateTime,
}

impl TryFrom<IntakeReviewRow> for IntakeReview {
    type Error = ApiError;

    fn try_from(row: IntakeReviewRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            intake_request_id: row.intake_request_id,
            review_type: serde_json::from_value(row.review_type)
                .map_err(|error| ApiError::bad_request(error.to_string()))?,
            decision: serde_json::from_value(row.decision)
                .map_err(|error| ApiError::bad_request(error.to_string()))?,
            reviewer_subject: row.reviewer_subject,
            reviewer_role: row.reviewer_role,
            comment: row.comment,
            created_at: row.created_at,
        })
    }
}

#[derive(Debug, sqlx::FromRow)]
struct StatusTransitionEventRow {
    id: Uuid,
    intake_request_id: Uuid,
    from_status: Option<serde_json::Value>,
    to_status: serde_json::Value,
    transitioned_by: String,
    actor_role: String,
    reason: String,
    automatic: bool,
    created_at: OffsetDateTime,
}

impl TryFrom<StatusTransitionEventRow> for StatusTransitionEvent {
    type Error = ApiError;

    fn try_from(row: StatusTransitionEventRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            intake_request_id: row.intake_request_id,
            from_status: row
                .from_status
                .map(serde_json::from_value)
                .transpose()
                .map_err(|error| ApiError::bad_request(error.to_string()))?,
            to_status: serde_json::from_value(row.to_status)
                .map_err(|error| ApiError::bad_request(error.to_string()))?,
            transitioned_by: row.transitioned_by,
            actor_role: row.actor_role,
            reason: row.reason,
            automatic: row.automatic,
            created_at: row.created_at,
        })
    }
}

#[derive(Debug, sqlx::FromRow)]
struct WorkflowAssignmentRow {
    id: Uuid,
    intake_request_id: Uuid,
    queue_role: String,
    queue_action: String,
    review_type: Option<serde_json::Value>,
    assignee_subject: String,
    assignee_email: Option<String>,
    assigned_by: String,
    note: Option<String>,
    active: bool,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
}

impl TryFrom<WorkflowAssignmentRow> for WorkflowAssignment {
    type Error = ApiError;

    fn try_from(row: WorkflowAssignmentRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            intake_request_id: row.intake_request_id,
            queue_role: row.queue_role,
            queue_action: row.queue_action,
            review_type: row
                .review_type
                .map(serde_json::from_value)
                .transpose()
                .map_err(|error| ApiError::bad_request(error.to_string()))?,
            assignee_subject: row.assignee_subject,
            assignee_email: row.assignee_email,
            assigned_by: row.assigned_by,
            note: row.note,
            active: row.active,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

#[derive(Debug, sqlx::FromRow)]
struct ClarificationItemRow {
    id: Uuid,
    intake_request_id: Uuid,
    queue_role: String,
    queue_action: String,
    review_type: Option<serde_json::Value>,
    question: String,
    requested_by: String,
    requested_role: String,
    response: Option<String>,
    response_by: Option<String>,
    status: serde_json::Value,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
}

impl TryFrom<ClarificationItemRow> for ClarificationItem {
    type Error = ApiError;

    fn try_from(row: ClarificationItemRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            intake_request_id: row.intake_request_id,
            queue_role: row.queue_role,
            queue_action: row.queue_action,
            review_type: row
                .review_type
                .map(serde_json::from_value)
                .transpose()
                .map_err(|error| ApiError::bad_request(error.to_string()))?,
            question: row.question,
            requested_by: row.requested_by,
            requested_role: row.requested_role,
            response: row.response,
            response_by: row.response_by,
            status: serde_json::from_value(row.status)
                .map_err(|error| ApiError::bad_request(error.to_string()))?,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

#[derive(Debug, sqlx::FromRow)]
struct EvidenceItemRow {
    id: Uuid,
    intake_request_id: Uuid,
    obligation_id: Option<String>,
    control_mapping: Option<String>,
    evidence_type: serde_json::Value,
    title: String,
    description: Option<String>,
    uri: Option<String>,
    submitted_by: String,
    created_at: OffsetDateTime,
}

impl TryFrom<EvidenceItemRow> for EvidenceItem {
    type Error = ApiError;

    fn try_from(row: EvidenceItemRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            intake_request_id: row.intake_request_id,
            obligation_id: row.obligation_id,
            control_mapping: row.control_mapping,
            evidence_type: serde_json::from_value(row.evidence_type)
                .map_err(|error| ApiError::bad_request(error.to_string()))?,
            title: row.title,
            description: row.description,
            uri: row.uri,
            submitted_by: row.submitted_by,
            created_at: row.created_at,
        })
    }
}

#[derive(Debug, sqlx::FromRow)]
struct IntakeRequestRow {
    id: Uuid,
    title: String,
    summary: String,
    request_kind: serde_json::Value,
    status: serde_json::Value,
    business_sponsor: String,
    data_owner: String,
    requested_by: String,
    data_sources: serde_json::Value,
    intended_use: String,
    classifications: serde_json::Value,
    contains_cui: bool,
    contains_pii: bool,
    ai_training_approved: bool,
    governance_profile: serde_json::Value,
    required_reviews: serde_json::Value,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
}

impl TryFrom<IntakeRequestRow> for IntakeRequest {
    type Error = ApiError;

    fn try_from(row: IntakeRequestRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            title: row.title,
            summary: row.summary,
            request_kind: serde_json::from_value(row.request_kind)
                .map_err(|error| ApiError::bad_request(error.to_string()))?,
            status: serde_json::from_value::<IntakeStatus>(row.status)
                .map_err(|error| ApiError::bad_request(error.to_string()))?,
            business_sponsor: row.business_sponsor,
            data_owner: row.data_owner,
            requested_by: row.requested_by,
            data_sources: serde_json::from_value(row.data_sources)
                .map_err(|error| ApiError::bad_request(error.to_string()))?,
            intended_use: row.intended_use,
            classifications: serde_json::from_value(row.classifications)
                .map_err(|error| ApiError::bad_request(error.to_string()))?,
            contains_cui: row.contains_cui,
            contains_pii: row.contains_pii,
            ai_training_approved: row.ai_training_approved,
            governance_profile: serde_json::from_value(row.governance_profile)
                .map_err(|error| ApiError::bad_request(error.to_string()))?,
            required_reviews: serde_json::from_value::<Vec<RequiredReview>>(row.required_reviews)
                .map_err(|error| ApiError::bad_request(error.to_string()))?,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}
