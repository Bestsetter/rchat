use dotenvy::dotenv;
use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

mod api;
mod config;
mod errors;
mod middleware;
mod models;
mod services;
mod state;
mod ws;

use config::Config;
use state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv().ok();
    init_tracing();

    let config = Config::from_env()?;
    let host = config.app.host.clone();
    let port = config.app.port;

    let state = AppState::new(config).await?;

    let app = axum::Router::new()
        .nest("/api/v1", api::router())
        .merge(ws::router())
        .with_state(state)
        .layer(tower_http::cors::CorsLayer::permissive())
        .layer(tower_http::trace::TraceLayer::new_for_http());

    let addr = format!("{host}:{port}");
    let listener = TcpListener::bind(&addr).await?;
    info!("rchat backend listening on {addr}");

    axum::serve(listener, app).await?;
    Ok(())
}

fn init_tracing() {
    let fmt = std::env::var("LOG_FORMAT").unwrap_or_else(|_| "pretty".into());
    let filter = EnvFilter::from_default_env();

    if fmt == "json" {
        tracing_subscriber::registry()
            .with(filter)
            .with(tracing_subscriber::fmt::layer().json())
            .init();
    } else {
        tracing_subscriber::registry()
            .with(filter)
            .with(tracing_subscriber::fmt::layer().pretty())
            .init();
    }
}
