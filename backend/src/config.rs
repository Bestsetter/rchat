use anyhow::Context;
use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub app: AppConfig,
    pub database: DatabaseConfig,
    pub redis: RedisConfig,
    pub jwt: JwtConfig,
    pub s3: S3Config,
    pub cors: CorsConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub env: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
    pub min_connections: u32,
}

#[derive(Debug, Deserialize, Clone)]
pub struct RedisConfig {
    pub url: String,
    pub pool_size: usize,
}

#[derive(Debug, Deserialize, Clone)]
pub struct JwtConfig {
    pub secret: String,
    pub access_token_expiry_secs: u64,
    pub refresh_token_expiry_secs: u64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct S3Config {
    pub endpoint: String,
    pub access_key: String,
    pub secret_key: String,
    pub bucket: String,
    pub region: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct CorsConfig {
    pub allowed_origins: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let cfg = config::Config::builder()
            // App
            .set_default("app.host", "0.0.0.0")?
            .set_default("app.port", 8080)?
            .set_default("app.env", "development")?
            // Database defaults
            .set_default("database.max_connections", 10)?
            .set_default("database.min_connections", 2)?
            // Redis defaults
            .set_default("redis.pool_size", 10)?
            // JWT defaults
            .set_default("jwt.access_token_expiry_secs", 900u64)?
            .set_default("jwt.refresh_token_expiry_secs", 604800u64)?
            // S3 defaults
            .set_default("s3.region", "us-east-1")?
            .set_default("s3.bucket", "rchat-files")?
            // CORS defaults
            .set_default("cors.allowed_origins", "http://localhost:5173")?
            // Environment variables (APP_HOST → app.host, etc.)
            .add_source(
                config::Environment::default()
                    .separator("_")
                    .prefix_separator("_")
                    .try_parsing(true),
            )
            .build()
            .context("failed to build config")?;

        cfg.try_deserialize().context("failed to deserialize config")
    }

    pub fn is_production(&self) -> bool {
        self.app.env == "production"
    }
}
