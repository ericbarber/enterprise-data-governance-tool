mod classification;
mod education;
mod health;
mod intake;

use axum::routing::post;
use axum::{Router, routing::get};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/healthz", get(health::healthz))
        .route("/readyz", get(health::readyz))
        .route("/api/v1/education/content", get(education::content))
        .route(
            "/api/v1/classification/catalog",
            get(classification::catalog),
        )
        .route(
            "/api/v1/classification/obligation-matrix",
            get(classification::obligation_matrix),
        )
        .route(
            "/api/v1/classification/evaluate",
            post(classification::evaluate),
        )
        .route("/api/v1/workflow/queue", get(intake::list_workflow_queue))
        .route(
            "/api/v1/intake-requests",
            post(intake::create_intake_request).get(intake::list_intake_requests),
        )
        .route(
            "/api/v1/intake-requests/",
            post(intake::create_intake_request).get(intake::list_intake_requests),
        )
        .route(
            "/api/v1/intake-requests/{id}",
            get(intake::get_intake_request),
        )
        .route(
            "/api/v1/intake-requests/{id}/reviews",
            post(intake::create_review).get(intake::list_reviews),
        )
        .route(
            "/api/v1/intake-requests/{id}/transitions",
            post(intake::create_transition).get(intake::list_transitions),
        )
        .route(
            "/api/v1/intake-requests/{id}/assignments",
            post(intake::assign_workflow_item).get(intake::list_assignments),
        )
        .route(
            "/api/v1/intake-requests/{id}/clarifications",
            post(intake::create_clarification).get(intake::list_clarifications),
        )
        .route(
            "/api/v1/intake-requests/{id}/clarifications/{clarification_id}/response",
            post(intake::respond_clarification),
        )
        .route(
            "/api/v1/intake-requests/{id}/evidence",
            post(intake::create_evidence).get(intake::list_evidence),
        )
        .route(
            "/api/v1/intake-requests/{id}/assurance",
            get(intake::get_assurance),
        )
}
