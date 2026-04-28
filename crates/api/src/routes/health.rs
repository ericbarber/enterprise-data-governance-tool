use axum::{Json, extract::State};

use crate::{error::ApiResult, models::HealthResponse, state::AppState};

pub async fn healthz() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "digc-api",
    })
}

pub async fn readyz(State(state): State<AppState>) -> ApiResult<Json<HealthResponse>> {
    sqlx::query("select 1").execute(&state.pool).await?;

    Ok(Json(HealthResponse {
        status: "ready",
        service: "digc-api",
    }))
}
