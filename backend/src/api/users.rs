use axum::{extract::{Query, State}, Json};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::{
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::user::UserDto,
    services::user as user_svc,
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    pub q: String,
    #[serde(default = "default_limit")]
    pub limit: i64,
}

fn default_limit() -> i64 { 20 }

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateProfileRequest {
    #[validate(length(min = 1, max = 50))]
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
}

pub async fn me(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<UserDto>> {
    let user = user_svc::find_by_id(&state.db, auth.user_id)
        .await
        .map_err(AppError::Internal)?
        .ok_or(AppError::NotFound)?;

    Ok(Json(UserDto::from(user)))
}

pub async fn update_me(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<UpdateProfileRequest>,
) -> AppResult<Json<UserDto>> {
    body.validate().map_err(|e| AppError::Validation(e.to_string()))?;

    let user = user_svc::update_profile(
        &state.db,
        auth.user_id,
        body.display_name.as_deref(),
        body.avatar_url.as_deref(),
    )
    .await
    .map_err(AppError::Internal)?;

    Ok(Json(UserDto::from(user)))
}

pub async fn search(
    State(state): State<AppState>,
    _auth: AuthUser,
    Query(params): Query<SearchQuery>,
) -> AppResult<Json<serde_json::Value>> {
    let limit = params.limit.clamp(1, 50);
    let users = user_svc::search(&state.db, &params.q, limit)
        .await
        .map_err(AppError::Internal)?;

    Ok(Json(serde_json::json!({ "users": users })))
}
