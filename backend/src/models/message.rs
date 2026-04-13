use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "message_type", rename_all = "lowercase")]
pub enum MessageType {
    Text,
    Image,
    File,
    Audio,
    Video,
    System,
}

/// Full DB row
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Message {
    pub id: Uuid,
    pub conversation_id: Uuid,
    pub sender_id: Uuid,
    pub r#type: MessageType,
    pub content: Option<String>,
    pub file_key: Option<String>,
    pub file_meta: Option<Value>,
    pub reply_to_id: Option<Uuid>,
    pub is_deleted: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Public representation sent to clients
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageDto {
    pub id: Uuid,
    pub conversation_id: Uuid,
    pub sender_id: Uuid,
    pub r#type: MessageType,
    pub content: Option<String>,
    pub file_key: Option<String>,
    pub file_meta: Option<Value>,
    pub reply_to_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

impl From<Message> for MessageDto {
    fn from(m: Message) -> Self {
        Self {
            id: m.id,
            conversation_id: m.conversation_id,
            sender_id: m.sender_id,
            r#type: m.r#type,
            content: m.content,
            file_key: m.file_key,
            file_meta: m.file_meta,
            reply_to_id: m.reply_to_id,
            created_at: m.created_at,
        }
    }
}

/// Cursor for pagination (base64-encoded JSON)
#[derive(Debug, Serialize, Deserialize)]
pub struct MessageCursor {
    pub created_at: DateTime<Utc>,
    pub id: Uuid,
}
