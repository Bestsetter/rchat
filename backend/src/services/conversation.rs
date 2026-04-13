use anyhow::Context;
use sqlx::PgPool;
use uuid::Uuid;

use crate::models::{
    conversation::{
        Conversation, ConversationDto, ConversationMember, ConversationSummaryDto,
        ConversationType, LastMessagePreview, MemberDto,
    },
    user::UserDto,
};

/// List all conversations the user is a member of, ordered by most recent message
pub async fn list_for_user(
    db: &PgPool,
    user_id: Uuid,
) -> anyhow::Result<Vec<ConversationSummaryDto>> {
    // Fetch conversations with unread count and last message in one query
    let rows = sqlx::query!(
        r#"
        SELECT
            c.id,
            c.type AS "conv_type: ConversationType",
            c.name,
            c.avatar_url,
            c.updated_at,
            -- unread count: messages after last_read_at
            (
                SELECT COUNT(*) FROM messages m
                WHERE m.conversation_id = c.id
                  AND m.is_deleted = FALSE
                  AND m.sender_id != $1
                  AND (cm.last_read_at IS NULL OR m.created_at > cm.last_read_at)
            ) AS "unread_count!: i64",
            -- last message
            (SELECT m2.id   FROM messages m2 WHERE m2.conversation_id = c.id AND NOT m2.is_deleted ORDER BY m2.created_at DESC LIMIT 1) AS last_msg_id,
            (SELECT m2.content FROM messages m2 WHERE m2.conversation_id = c.id AND NOT m2.is_deleted ORDER BY m2.created_at DESC LIMIT 1) AS last_msg_content,
            (SELECT m2.sender_id FROM messages m2 WHERE m2.conversation_id = c.id AND NOT m2.is_deleted ORDER BY m2.created_at DESC LIMIT 1) AS last_msg_sender_id,
            (SELECT m2.created_at FROM messages m2 WHERE m2.conversation_id = c.id AND NOT m2.is_deleted ORDER BY m2.created_at DESC LIMIT 1) AS last_msg_created_at
        FROM conversations c
        JOIN conversation_members cm ON cm.conversation_id = c.id AND cm.user_id = $1
        ORDER BY c.updated_at DESC
        "#,
        user_id
    )
    .fetch_all(db)
    .await
    .context("list_for_user failed")?;

    let result = rows
        .into_iter()
        .map(|r| ConversationSummaryDto {
            id: r.id,
            r#type: r.conv_type,
            name: r.name,
            avatar_url: r.avatar_url,
            unread_count: r.unread_count,
            last_message: r.last_msg_id.map(|id| LastMessagePreview {
                id,
                content: r.last_msg_content,
                sender_id: r.last_msg_sender_id.unwrap(),
                created_at: r.last_msg_created_at.unwrap(),
            }),
            updated_at: r.updated_at,
        })
        .collect();

    Ok(result)
}

/// Get full conversation detail with members list
pub async fn get_with_members(
    db: &PgPool,
    conversation_id: Uuid,
    caller_id: Uuid,
) -> anyhow::Result<Option<ConversationDto>> {
    // Check membership first
    let is_member = sqlx::query_scalar!(
        "SELECT EXISTS(SELECT 1 FROM conversation_members WHERE conversation_id = $1 AND user_id = $2)",
        conversation_id,
        caller_id
    )
    .fetch_one(db)
    .await
    .context("membership check failed")?
    .unwrap_or(false);

    if !is_member {
        return Ok(None);
    }

    let conv = sqlx::query_as!(
        Conversation,
        r#"SELECT id, type AS "type: ConversationType", name, avatar_url, created_by, created_at, updated_at
           FROM conversations WHERE id = $1"#,
        conversation_id
    )
    .fetch_optional(db)
    .await
    .context("get conversation failed")?;

    let Some(conv) = conv else { return Ok(None) };

    let members = get_members(db, conversation_id).await?;

    Ok(Some(ConversationDto {
        id: conv.id,
        r#type: conv.r#type,
        name: conv.name,
        avatar_url: conv.avatar_url,
        created_by: conv.created_by,
        members,
        created_at: conv.created_at,
        updated_at: conv.updated_at,
    }))
}

async fn get_members(db: &PgPool, conversation_id: Uuid) -> anyhow::Result<Vec<MemberDto>> {
    let rows = sqlx::query!(
        r#"
        SELECT
            u.id, u.username, u.email, u.display_name, u.avatar_url, u.created_at,
            cm.role, cm.joined_at, cm.last_read_at
        FROM conversation_members cm
        JOIN users u ON u.id = cm.user_id
        WHERE cm.conversation_id = $1
        ORDER BY cm.joined_at
        "#,
        conversation_id
    )
    .fetch_all(db)
    .await
    .context("get_members failed")?;

    Ok(rows
        .into_iter()
        .map(|r| MemberDto {
            user: UserDto {
                id: r.id,
                username: r.username,
                email: r.email,
                display_name: r.display_name,
                avatar_url: r.avatar_url,
                created_at: r.created_at,
            },
            role: r.role,
            joined_at: r.joined_at,
            last_read_at: r.last_read_at,
        })
        .collect())
}

/// Create a direct message conversation between two users.
/// Returns existing conversation if one already exists.
pub async fn find_or_create_direct(
    db: &PgPool,
    creator_id: Uuid,
    other_id: Uuid,
) -> anyhow::Result<Conversation> {
    // Find existing direct conversation between these two users
    let existing = sqlx::query_as!(
        Conversation,
        r#"
        SELECT c.id, c.type AS "type: ConversationType", c.name, c.avatar_url,
               c.created_by, c.created_at, c.updated_at
        FROM conversations c
        JOIN conversation_members cm1 ON cm1.conversation_id = c.id AND cm1.user_id = $1
        JOIN conversation_members cm2 ON cm2.conversation_id = c.id AND cm2.user_id = $2
        WHERE c.type = 'direct'
        LIMIT 1
        "#,
        creator_id,
        other_id
    )
    .fetch_optional(db)
    .await
    .context("find_or_create_direct lookup failed")?;

    if let Some(existing) = existing {
        return Ok(existing);
    }

    // Create new
    let mut tx = db.begin().await.context("begin tx failed")?;

    let conv = sqlx::query_as!(
        Conversation,
        r#"INSERT INTO conversations (type, created_by)
           VALUES ('direct', $1)
           RETURNING id, type AS "type: ConversationType", name, avatar_url, created_by, created_at, updated_at"#,
        creator_id
    )
    .fetch_one(&mut *tx)
    .await
    .context("create direct conversation failed")?;

    sqlx::query!(
        "INSERT INTO conversation_members (conversation_id, user_id, role) VALUES ($1, $2, 'owner'), ($1, $3, 'member')",
        conv.id,
        creator_id,
        other_id
    )
    .execute(&mut *tx)
    .await
    .context("insert members failed")?;

    tx.commit().await.context("commit tx failed")?;
    Ok(conv)
}

/// Create a group conversation
pub async fn create_group(
    db: &PgPool,
    creator_id: Uuid,
    name: &str,
    member_ids: &[Uuid],
) -> anyhow::Result<Conversation> {
    let mut tx = db.begin().await?;

    let conv = sqlx::query_as!(
        Conversation,
        r#"INSERT INTO conversations (type, name, created_by)
           VALUES ('group', $1, $2)
           RETURNING id, type AS "type: ConversationType", name, avatar_url, created_by, created_at, updated_at"#,
        name,
        creator_id
    )
    .fetch_one(&mut *tx)
    .await
    .context("create group failed")?;

    // Insert creator as owner
    sqlx::query!(
        "INSERT INTO conversation_members (conversation_id, user_id, role) VALUES ($1, $2, 'owner')",
        conv.id,
        creator_id
    )
    .execute(&mut *tx)
    .await?;

    // Insert other members
    for uid in member_ids.iter().filter(|&&id| id != creator_id) {
        sqlx::query!(
            "INSERT INTO conversation_members (conversation_id, user_id, role) VALUES ($1, $2, 'member') ON CONFLICT DO NOTHING",
            conv.id,
            uid
        )
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(conv)
}

pub async fn add_members(
    db: &PgPool,
    conversation_id: Uuid,
    caller_id: Uuid,
    user_ids: &[Uuid],
) -> anyhow::Result<()> {
    // Verify caller is owner or admin
    let role: Option<String> = sqlx::query_scalar!(
        "SELECT role FROM conversation_members WHERE conversation_id = $1 AND user_id = $2",
        conversation_id,
        caller_id
    )
    .fetch_optional(db)
    .await?;

    if !matches!(role.as_deref(), Some("owner") | Some("admin")) {
        anyhow::bail!("forbidden");
    }

    for uid in user_ids {
        sqlx::query!(
            "INSERT INTO conversation_members (conversation_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
            conversation_id,
            uid
        )
        .execute(db)
        .await?;
    }
    Ok(())
}

pub async fn remove_member(
    db: &PgPool,
    conversation_id: Uuid,
    caller_id: Uuid,
    target_id: Uuid,
) -> anyhow::Result<()> {
    // Users can remove themselves; otherwise need owner/admin
    if caller_id != target_id {
        let role: Option<String> = sqlx::query_scalar!(
            "SELECT role FROM conversation_members WHERE conversation_id = $1 AND user_id = $2",
            conversation_id,
            caller_id
        )
        .fetch_optional(db)
        .await?;

        if !matches!(role.as_deref(), Some("owner") | Some("admin")) {
            anyhow::bail!("forbidden");
        }
    }

    sqlx::query!(
        "DELETE FROM conversation_members WHERE conversation_id = $1 AND user_id = $2",
        conversation_id,
        target_id
    )
    .execute(db)
    .await?;

    Ok(())
}

pub async fn is_member(db: &PgPool, conversation_id: Uuid, user_id: Uuid) -> anyhow::Result<bool> {
    let exists = sqlx::query_scalar!(
        "SELECT EXISTS(SELECT 1 FROM conversation_members WHERE conversation_id = $1 AND user_id = $2)",
        conversation_id,
        user_id
    )
    .fetch_one(db)
    .await?
    .unwrap_or(false);
    Ok(exists)
}

pub async fn mark_read(db: &PgPool, conversation_id: Uuid, user_id: Uuid) -> anyhow::Result<()> {
    sqlx::query!(
        "UPDATE conversation_members SET last_read_at = NOW() WHERE conversation_id = $1 AND user_id = $2",
        conversation_id,
        user_id
    )
    .execute(db)
    .await?;
    Ok(())
}
