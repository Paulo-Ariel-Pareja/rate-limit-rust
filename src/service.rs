use redis::{AsyncCommands, Client};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

use crate::config::Config;
use crate::error::AppError;

pub struct ValidationService {
    redis_client: Client,
    cache_ttl_sec: u64,
}

impl ValidationService {
    pub async fn new(config: &Config) -> anyhow::Result<Self> {
        let redis_client = Client::open(config.redis_url())?;
        
        // Probar la conexión
        let mut conn = redis_client.get_async_connection().await?;
        let _: String = redis::cmd("PING").query_async(&mut conn).await?;
        
        tracing::info!("✅ Conexión a Redis establecida exitosamente");

        Ok(ValidationService {
            redis_client,
            cache_ttl_sec: config.cache_ttl_sec,
        })
    }

    pub async fn validate_request(
        &self,
        body: Value,
        client_id: &str,
    ) -> Result<(), AppError> {
        // Generar hash único basado en cliente y body
        let request_hash = self.generate_hash(client_id, &body)?;
        
        tracing::info!("🔍 Validating request for client: '{}', hash: '{}'", client_id, request_hash);
        tracing::info!("📝 Body received: {}", serde_json::to_string(&body).unwrap_or_default());

        // Verificar si existe en Redis
        let mut conn = self.redis_client.get_async_connection().await?;
        let cached_request: Option<String> = conn.get(&request_hash).await?;

        tracing::info!("🔍 Redis GET result for key '{}': {:?}", request_hash, cached_request);

        if let Some(cached_data) = cached_request {
            tracing::info!("🚫 DUPLICATE REQUEST FOUND: {}", cached_data);
            return Err(AppError::DuplicateRequest);
        }

        tracing::info!("✅ Request is NEW, caching with TTL: {} seconds", self.cache_ttl_sec);

        // Guardar en Redis con TTL
        let cache_data = serde_json::json!({
            "clientId": client_id,
            "timestamp": chrono::Utc::now().timestamp_millis()
        });

        let set_result: String = conn.set_ex(
            &request_hash,
            &cache_data.to_string(),
            self.cache_ttl_sec,
        ).await?;

        tracing::info!("💾 Redis SET_EX result: '{}' for key: '{}'", set_result, request_hash);

        // Verificar inmediatamente que se guardó
        let verify: Option<String> = conn.get(&request_hash).await?;
        tracing::info!("✅ Verification GET: {:?}", verify);

        Ok(())
    }

    fn generate_hash(&self, client_id: &str, body: &Value) -> Result<String, AppError> {
        let mut hasher = Sha256::new();

        // Normalizar el body para evitar diferencias por orden de propiedades
        let normalized_body = self.normalize_json(body)?;
        
        let data = format!("{}:{}", client_id, normalized_body);
        hasher.update(data.as_bytes());
        
        Ok(hex::encode(hasher.finalize()))
    }

    fn normalize_json(&self, value: &Value) -> Result<String, AppError> {
        match value {
            Value::Null => Ok(String::new()),
            Value::String(s) => Ok(s.clone()),
            Value::Object(obj) => {
                // Ordenar las claves para normalización
                let mut sorted_map = BTreeMap::new();
                for (key, val) in obj {
                    sorted_map.insert(key.clone(), val.clone());
                }
                Ok(serde_json::to_string(&sorted_map)?)
            }
            _ => Ok(serde_json::to_string(value)?),
        }
    }
}