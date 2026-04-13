use axum::{extract::State, http::StatusCode, Json};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::{
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::user::UserDto,
    services::{auth as auth_svc, user as user_svc},
    state::AppState,
};

// ── Request / Response types ────────────────────────────────────────────────

#[derive(Debug, Deserialize, Validate)]
pub struct RegisterRequest {
    #[validate(length(min = 3, max = 30, message = "username must be 3-30 characters"))]
    pub username: String,
    #[validate(email(message = "invalid email"))]
    pub email: String,
    #[validate(length(min = 6, message = "password must be at least 6 characters"))]
    pub password: String,
    #[validate(length(min = 1, max = 50, message = "display_name required"))]
    pub display_name: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(email)]
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
    pub user_id: String,
    pub jti: String,
}

#[derive(Debug, Deserialize)]
pub struct LogoutRequest {
    pub refresh_token: String,
    pub jti: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: u64,
    pub user: UserDto,
}

#[derive(Debug, Serialize)]
pub struct RefreshResponse {
    pub access_token: String,
    pub expires_in: u64,
}

// ── Handlers ────────────────────────────────────────────────────────────────

pub async fn register(
    State(state): State<AppState>,
    Json(body): Json<RegisterRequest>,
) -> AppResult<(StatusCode, Json<serde_json::Value>)> {
    body.validate().map_err(|e| AppError::Validation(e.to_string()))?;

    if user_svc::email_exists(&state.db, &body.email)
        .await
        .map_err(|e| AppError::Internal(e))?
    {
        return Err(AppError::Conflict("email already taken".into()));
    }
    if user_svc::username_exists(&state.db, &body.username)
        .await
        .map_err(|e| AppError::Internal(e))?
    {
        return Err(AppError::Conflict("username already taken".into()));
    }

    let password_hash = auth_svc::hash_password(&body.password)
        .map_err(|e| AppError::Internal(e))?;

    let user = user_svc::create(&state.db, &body.username, &body.email, &body.display_name, &password_hash)
        .await
        .map_err(|e| AppError::Internal(e))?;

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({ "user": UserDto::from(user) })),
    ))
}

pub async fn login(
    State(state): State<AppState>,
    Json(body): Json<LoginRequest>,
) -> AppResult<Json<AuthResponse>> {
    body.validate().map_err(|e| AppError::Validation(e.to_string()))?;

    let user = user_svc::find_by_email(&state.db, &body.email)
        .await
        .map_err(|e| AppError::Internal(e))?
        .ok_or(AppError::Unauthorized)?;

    let valid = auth_svc::verify_password(&body.password, &user.password_hash)
        .map_err(|e| AppError::Internal(e))?;
    if !valid {
        return Err(AppError::Unauthorized);
    }

    let jti = Uuid::new_v4().to_string();
    let (access_token, _) = auth_svc::issue_access_token(user.id, &state.config.jwt)
        .map_err(|e| AppError::Internal(e))?;

    let refresh_token = auth_svc::generate_refresh_token();
    auth_svc::store_refresh_token(
        &state.redis,
        user.id,
        &jti,
        &refresh_token,
        state.config.jwt.refresh_token_expiry_secs,
    )
    .await
    .map_err(|e| AppError::Internal(e))?;

    Ok(Json(AuthResponse {
        access_token,
        refresh_token,
        expires_in: state.config.jwt.access_token_expiry_secs,
        user: UserDto::from(user),
    }))
}

pub async fn refresh(
    State(state): State<AppState>,
    Json(body): Json<RefreshRequest>,
) -> AppResult<Json<RefreshResponse>> {
    let user_id = Uuid::parse_str(&body.user_id).map_err(|_| AppError::Unauthorized)?;

    let valid = auth_svc::validate_refresh_token(&state.redis, user_id, &body.jti, &body.refresh_token)
        .await
        .map_err(|e| AppError::Internal(e))?;

    if !valid {
        return Err(AppError::Unauthorized);
    }

    let (access_token, _) = auth_svc::issue_access_token(user_id, &state.config.jwt)
        .map_err(|e| AppError::Internal(e))?;

    Ok(Json(RefreshResponse {
        access_token,
        expires_in: state.config.jwt.access_token_expiry_secs,
    }))
}

pub async fn logout(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<LogoutRequest>,
) -> AppResult<StatusCode> {
    // Revoke refresh token
    auth_svc::revoke_refresh_token(&state.redis, auth.user_id, &body.jti)
        .await
        .map_err(AppError::Internal)?;

    // Denylist the current access token JTI for its remaining lifetime.
    // We use the configured expiry as a safe upper bound (actual remaining
    // could be less, but Redis TTL expiry handles cleanup either way).
    let remaining = state.config.jwt.access_token_expiry_secs as i64;
    auth_svc::denylist_access_token(&state.redis, &auth.jti, remaining)
        .await
        .map_err(AppError::Internal)?;

    Ok(StatusCode::OK)
}
