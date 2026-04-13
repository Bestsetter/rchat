use axum::{
    async_trait,
    extract::FromRequestParts,
    http::{header, request::Parts, StatusCode},
    response::{IntoResponse, Response},
};
use uuid::Uuid;

use crate::{
    errors::AppError,
    services::auth::{is_token_denylisted, verify_access_token},
    state::AppState,
};

/// Extractor that validates JWT and provides the authenticated user ID
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub jti: String,
}

#[async_trait]
impl FromRequestParts<AppState> for AuthUser {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| AppError::Unauthorized.into_response())?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or_else(|| AppError::Unauthorized.into_response())?;

        let claims = verify_access_token(token, &state.config.jwt)
            .map_err(|_| AppError::Unauthorized.into_response())?;

        // Check denylist (revoked tokens)
        let denylisted = is_token_denylisted(&state.redis, &claims.jti)
            .await
            .map_err(|e| {
                tracing::error!("denylist check failed: {e:#}");
                AppError::Internal(e.into()).into_response()
            })?;

        if denylisted {
            return Err(AppError::Unauthorized.into_response());
        }

        let user_id = Uuid::parse_str(&claims.sub)
            .map_err(|_| AppError::Unauthorized.into_response())?;

        Ok(AuthUser {
            user_id,
            jti: claims.jti,
        })
    }
}
