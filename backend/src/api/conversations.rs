use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use uuid::Uuid;
use validator::Validate;

use crate::{
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::conversation::ConversationType,
    services::conversation as conv_svc,
    state::AppState,
};

#[derive(Debug, Deserialize, Validate)]
pub struct CreateConversationRequest {
    pub r#type: ConversationType,
    #[validate(length(min = 1))]
    pub member_ids: Vec<Uuid>,
    // Required for group, ignored for direct
    pub name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AddMembersRequest {
    pub user_ids: Vec<Uuid>,
}

pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<serde_json::Value>> {
    let convs = conv_svc::list_for_user(&state.db, auth.user_id)
        .await
        .map_err(AppError::Internal)?;
    Ok(Json(serde_json::json!({ "conversations": convs })))
}

pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<CreateConversationRequest>,
) -> AppResult<(StatusCode, Json<serde_json::Value>)> {
    body.validate().map_err(|e| AppError::Validation(e.to_string()))?;

    let conv = match body.r#type {
        ConversationType::Direct => {
            let other = body
                .member_ids
                .into_iter()
                .find(|&id| id != auth.user_id)
                .ok_or_else(|| AppError::Validation("member_ids must contain the other user".into()))?;
            conv_svc::find_or_create_direct(&state.db, auth.user_id, other)
                .await
                .map_err(AppError::Internal)?
        }
        ConversationType::Group => {
            let name = body
                .name
                .filter(|n| !n.is_empty())
                .ok_or_else(|| AppError::Validation("name is required for group conversations".into()))?;
            conv_svc::create_group(&state.db, auth.user_id, &name, &body.member_ids)
                .await
                .map_err(AppError::Internal)?
        }
    };

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({ "id": conv.id })),
    ))
}

pub async fn get(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(conv_id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    let conv = conv_svc::get_with_members(&state.db, conv_id, auth.user_id)
        .await
        .map_err(AppError::Internal)?
        .ok_or(AppError::Forbidden)?;

    Ok(Json(serde_json::json!({ "conversation": conv })))
}

pub async fn add_members(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(conv_id): Path<Uuid>,
    Json(body): Json<AddMembersRequest>,
) -> AppResult<StatusCode> {
    conv_svc::add_members(&state.db, conv_id, auth.user_id, &body.user_ids)
        .await
        .map_err(|e| {
            if e.to_string() == "forbidden" {
                AppError::Forbidden
            } else {
                AppError::Internal(e)
            }
        })?;
    Ok(StatusCode::OK)
}

pub async fn remove_member(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((conv_id, user_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    conv_svc::remove_member(&state.db, conv_id, auth.user_id, user_id)
        .await
        .map_err(|e| {
            if e.to_string() == "forbidden" {
                AppError::Forbidden
            } else {
                AppError::Internal(e)
            }
        })?;
    Ok(StatusCode::OK)
}
