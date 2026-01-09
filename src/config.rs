use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub port: u16,
    pub redis_host: String,
    pub redis_port: u16,
    pub redis_password: Option<String>,
    pub cache_ttl_sec: u64,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let port = env::var("PORT")
            .unwrap_or_else(|_| "3000".to_string())
            .parse::<u16>()?;

        let redis_host = env::var("REDIS_HOST")
            .unwrap_or_else(|_| "localhost".to_string());

        let redis_port = env::var("REDIS_PORT")
            .unwrap_or_else(|_| "6379".to_string())
            .parse::<u16>()?;

        let redis_password = env::var("REDIS_PASSWORD")
            .ok()
            .filter(|s| !s.is_empty());

        let cache_ttl_sec = env::var("CACHE_TTL_SEC")
            .unwrap_or_else(|_| "2".to_string())
            .parse::<u64>()?;

        Ok(Config {
            port,
            redis_host,
            redis_port,
            redis_password,
            cache_ttl_sec,
        })
    }

    pub fn redis_url(&self) -> String {
        match &self.redis_password {
            Some(password) => format!("redis://:{}@{}:{}", password, self.redis_host, self.redis_port),
            None => format!("redis://{}:{}", self.redis_host, self.redis_port),
        }
    }
}