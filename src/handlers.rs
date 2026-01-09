use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Json,
};
use serde_json::{json, Value};
use std::sync::Arc;

use crate::error::AppError;
use crate::service::ValidationService;

pub async fn validate_request(
    State(service): State<Arc<ValidationService>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, AppError> {
    // Extraer el header client
    let client_id = headers
        .get("client")
        .and_then(|h| h.to_str().ok())
        .ok_or(AppError::MissingClientHeader)?;

    // Validar el request
    service.validate_request(body, client_id).await?;

    Ok(Json(json!({
        "message": "Solicitud procesada exitosamente",
        "timestamp": chrono::Utc::now().to_rfc3339()
    })))
}

pub async fn health_check() -> Result<(StatusCode, Json<Value>), AppError> {
    Ok((
        StatusCode::OK,
        Json(json!({
            "status": "ok",
            "timestamp": chrono::Utc::now().to_rfc3339()
        })),
    ))
}