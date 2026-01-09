mod config;
mod error;
mod handlers;
mod service;

use axum::{
    routing::post,
    Router,
};
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::config::Config;
use crate::service::ValidationService;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Inicializar logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "api_rate_rust=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Cargar configuración
    dotenv::dotenv().ok();
    let config = Config::from_env()?;
    
    tracing::info!("Iniciando servidor en puerto {}", config.port);
    tracing::info!("Conectando a Redis en {}:{}", config.redis_host, config.redis_port);

    // Crear servicio de validación
    let validation_service = Arc::new(ValidationService::new(&config).await?);

    // Crear router
    let app = Router::new()
        .route("/validate", post(handlers::validate_request))
        .route("/health", post(handlers::health_check))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(validation_service);

    // Iniciar servidor
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", config.port)).await?;
    
    tracing::info!("🚀 Servidor iniciado en http://0.0.0.0:{}", config.port);
    
    axum::serve(listener, app).await?;

    Ok(())
}