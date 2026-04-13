use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::{
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::message::{MessageDto, MessageType},
    services::{
        conversation as conv_svc,
        message as msg_svc,
    },
    state::AppState,
    ws::hub::WsEvent,
};

#[derive(Debug, Deserialize, Validate)]
pub struct SendMessageRequest {
    pub r#type: Option<MessageType>,
    #[validate(length(min = 1, max = 4096))]
    pub content: String,
    pub reply_to_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub before: Option<String>,
    #[serde(default = "default_limit")]
    pub limit: i64,
}

fn default_limit() -> i64 { 50 }

#[derive(Debug, Serialize)]
pub struct MessagesResponse {
    pub messages: Vec<MessageDto>,
    pub has_more: bool,
    pub next_cursor: Option<String>,
}

pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(conv_id): Path<Uuid>,
    Query(params): Query<ListQuery>,
) -> AppResult<Json<MessagesResponse>> {
    // Verify membership
    let is_member = conv_svc::is_member(&state.db, conv_id, auth.user_id)
        .await
        .map_err(AppError::Internal)?;
    if !is_member {
        return Err(AppError::Forbidden);
    }

    let limit = params.limit.clamp(1, 100);
    let (messages, has_more) =
        msg_svc::list(&state.db, conv_id, params.before.as_deref(), limit)
            .await
            .map_err(AppError::Internal)?;

    let next_cursor = if has_more {
        messages.last().map(msg_svc::encode_cursor)
    } else {
        None
    };

    Ok(Json(MessagesResponse {
        messages,
        has_more,
        next_cursor,
    }))
}

pub async fn send(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(conv_id): Path<Uuid>,
    Json(body): Json<SendMessageRequest>,
) -> AppResult<(StatusCode, Json<MessageDto>)> {
    body.validate().map_err(|e| AppError::Validation(e.to_string()))?;

    // Verify membership
    let is_member = conv_svc::is_member(&state.db, conv_id, auth.user_id)
        .await
        .map_err(AppError::Internal)?;
    if !is_member {
        return Err(AppError::Forbidden);
    }

    let msg = msg_svc::send(
        &state.db,
        conv_id,
        auth.user_id,
        body.r#type.unwrap_or(MessageType::Text),
        Some(body.content),
        body.reply_to_id,
    )
    .await
    .map_err(AppError::Internal)?;

    // Publish to Redis so all WS connections receive the message
    let event = WsEvent::NewMessage(msg.clone());
    let channel = format!("conv:{conv_id}");
    if let Err(e) = state.pubsub.publish(&channel, &event).await {
        tracing::warn!("failed to publish message event: {e:#}");
    }

    Ok((StatusCode::CREATED, Json(msg)))
}

pub async fn delete(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((_conv_id, msg_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    let deleted = msg_svc::soft_delete(&state.db, msg_id, auth.user_id)
        .await
        .map_err(AppError::Internal)?;

    if !deleted {
        return Err(AppError::Forbidden);
    }

    Ok(StatusCode::OK)
}

pub async fn mark_read(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(conv_id): Path<Uuid>,
) -> AppResult<StatusCode> {
    let is_member = conv_svc::is_member(&state.db, conv_id, auth.user_id)
        .await
        .map_err(AppError::Internal)?;
    if !is_member {
        return Err(AppError::Forbidden);
    }

    conv_svc::mark_read(&state.db, conv_id, auth.user_id)
        .await
        .map_err(AppError::Internal)?;

    // Publish read receipt event
    let event = WsEvent::MessagesRead {
        conversation_id: conv_id,
        user_id: auth.user_id,
    };
    let channel = format!("conv:{conv_id}");
    if let Err(e) = state.pubsub.publish(&channel, &event).await {
        tracing::warn!("failed to publish read event: {e:#}");
    }

    Ok(StatusCode::OK)
}
