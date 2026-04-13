use std::sync::Arc;

use anyhow::Context;
use fred::prelude::*;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

use crate::config::Config;
use crate::ws::hub::PubSubHub;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub redis: RedisPool,
    pub pubsub: Arc<PubSubHub>,
    pub config: Arc<Config>,
}

impl AppState {
    pub async fn new(config: Config) -> anyhow::Result<Self> {
        let db = PgPoolOptions::new()
            .max_connections(config.database.max_connections)
            .min_connections(config.database.min_connections)
            .connect(&config.database.url)
            .await
            .context("failed to connect to PostgreSQL")?;

        // Run pending migrations on startup
        sqlx::migrate!("./migrations")
            .run(&db)
            .await
            .context("failed to run migrations")?;

        let redis_config = RedisConfig::from_url(&config.redis.url)
            .context("failed to parse Redis URL")?;
        let redis = RedisPool::new(
            redis_config,
            None,
            None,
            None,
            config.redis.pool_size,
        )
        .context("failed to create Redis pool")?;
        redis.connect();
        redis
            .wait_for_connect()
            .await
            .context("failed to connect to Redis")?;

        let pubsub = Arc::new(PubSubHub::new(config.redis.url.clone()));
        pubsub.start().await.context("failed to start PubSub hub")?;

        Ok(Self {
            db,
            redis,
            pubsub,
            config: Arc::new(config),
        })
    }
}
