use anyhow::Context;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::models::message::{Message, MessageCursor, MessageDto, MessageType};

pub async fn send(
    db: &PgPool,
    conversation_id: Uuid,
    sender_id: Uuid,
    msg_type: MessageType,
    content: Option<String>,
    reply_to_id: Option<Uuid>,
) -> anyhow::Result<MessageDto> {
    let msg = sqlx::query_as!(
        Message,
        r#"INSERT INTO messages (conversation_id, sender_id, type, content, reply_to_id)
           VALUES ($1, $2, $3, $4, $5)
           RETURNING id, conversation_id, sender_id,
                     type AS "type: MessageType",
                     content, file_key, file_meta, reply_to_id,
                     is_deleted, created_at, updated_at"#,
        conversation_id,
        sender_id,
        msg_type as MessageType,
        content,
        reply_to_id,
    )
    .fetch_one(db)
    .await
    .context("send message failed")?;

    // Bump conversation updated_at for ordering
    sqlx::query!(
        "UPDATE conversations SET updated_at = NOW() WHERE id = $1",
        conversation_id
    )
    .execute(db)
    .await?;

    Ok(MessageDto::from(msg))
}

/// Cursor-based pagination: returns up to `limit` messages before the cursor
pub async fn list(
    db: &PgPool,
    conversation_id: Uuid,
    before_cursor: Option<&str>,
    limit: i64,
) -> anyhow::Result<(Vec<MessageDto>, bool)> {
    let (before_at, before_id): (DateTime<Utc>, Uuid) = if let Some(cursor) = before_cursor {
        let bytes = URL_SAFE_NO_PAD
            .decode(cursor)
            .context("invalid cursor encoding")?;
        let c: MessageCursor =
            serde_json::from_slice(&bytes).context("invalid cursor payload")?;
        (c.created_at, c.id)
    } else {
        (Utc::now(), Uuid::max())
    };

    // Fetch limit+1 to determine has_more
    let rows = sqlx::query_as!(
        Message,
        r#"SELECT id, conversation_id, sender_id,
                  type AS "type: MessageType",
                  content, file_key, file_meta, reply_to_id,
                  is_deleted, created_at, updated_at
           FROM messages
           WHERE conversation_id = $1
             AND is_deleted = FALSE
             AND (created_at, id) < ($2, $3)
           ORDER BY created_at DESC, id DESC
           LIMIT $4"#,
        conversation_id,
        before_at,
        before_id,
        limit + 1,
    )
    .fetch_all(db)
    .await
    .context("list messages failed")?;

    let has_more = rows.len() as i64 > limit;
    let messages: Vec<MessageDto> = rows
        .into_iter()
        .take(limit as usize)
        .map(MessageDto::from)
        .collect();

    Ok((messages, has_more))
}

pub fn encode_cursor(msg: &MessageDto) -> String {
    let cursor = MessageCursor {
        created_at: msg.created_at,
        id: msg.id,
    };
    URL_SAFE_NO_PAD.encode(serde_json::to_vec(&cursor).unwrap())
}

pub async fn soft_delete(
    db: &PgPool,
    message_id: Uuid,
    caller_id: Uuid,
) -> anyhow::Result<bool> {
    // Only the sender can delete their own message
    let rows_affected = sqlx::query!(
        "UPDATE messages SET is_deleted = TRUE WHERE id = $1 AND sender_id = $2",
        message_id,
        caller_id
    )
    .execute(db)
    .await
    .context("soft_delete failed")?
    .rows_affected();

    Ok(rows_affected > 0)
}
