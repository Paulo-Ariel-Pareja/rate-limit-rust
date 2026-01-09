use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Header 'client' es requerido")]
    MissingClientHeader,
    
    #[error("Solicitud duplicada detectada")]
    DuplicateRequest,
    
    #[error("Error de Redis: {0}")]
    Redis(#[from] redis::RedisError),
    
    #[error("Error de serialización: {0}")]
    Serialization(#[from] serde_json::Error),
    
    #[error("Error interno del servidor: {0}")]
    Internal(#[from] anyhow::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message) = match &self {
            AppError::MissingClientHeader => (
                StatusCode::BAD_REQUEST,
                "Header \"client\" es requerido".to_string(),
            ),
            AppError::DuplicateRequest => (
                StatusCode::CONFLICT,
                "Solicitud duplicada detectada".to_string(),
            ),
            AppError::Redis(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Error de Redis: {}", err),
            ),
            AppError::Serialization(err) => (
                StatusCode::BAD_REQUEST,
                format!("Error de serialización: {}", err),
            ),
            AppError::Internal(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Error interno del servidor: {}", err),
            ),
        };

        let body = match self {
            AppError::DuplicateRequest => Json(json!({
                "statusCode": status.as_u16(),
                "message": error_message,
                "error": "Duplicate Request",
                "timestamp": chrono::Utc::now().to_rfc3339(),
            })),
            _ => Json(json!({
                "statusCode": status.as_u16(),
                "message": error_message,
                "timestamp": chrono::Utc::now().to_rfc3339(),
            })),
        };

        (status, body).into_response()
    }
}