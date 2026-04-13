use axum::{
    routing::{delete, get, patch, post},
    Router,
};

use crate::state::AppState;

pub mod auth;
pub mod conversations;
pub mod messages;
pub mod users;

pub fn router() -> Router<AppState> {
    Router::new()
        // Auth
        .route("/auth/register", post(auth::register))
        .route("/auth/login", post(auth::login))
        .route("/auth/refresh", post(auth::refresh))
        .route("/auth/logout", post(auth::logout))
        // Users
        .route("/users/me", get(users::me).patch(users::update_me))
        .route("/users/search", get(users::search))
        // Conversations
        .route("/conversations", get(conversations::list).post(conversations::create))
        .route("/conversations/:id", get(conversations::get))
        .route("/conversations/:id/members", post(conversations::add_members))
        .route("/conversations/:id/members/:user_id", delete(conversations::remove_member))
        // Messages
        .route("/conversations/:id/messages", get(messages::list).post(messages::send))
        .route("/conversations/:conv_id/messages/:msg_id", delete(messages::delete))
        .route("/conversations/:id/messages/read", patch(messages::mark_read))
}
