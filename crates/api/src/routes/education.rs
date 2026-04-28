use axum::Json;
use serde_json::Value;

pub async fn content() -> Json<Value> {
    Json(
        serde_json::from_str(include_str!("../education_content.json"))
            .expect("embedded education content must be valid JSON"),
    )
}
