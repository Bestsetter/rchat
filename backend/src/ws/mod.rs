pub mod handler;
pub mod hub;

use axum::{routing::get, Router};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/ws", get(handler::ws_upgrade))
}
