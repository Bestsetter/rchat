use anyhow::Context;
use sqlx::PgPool;
use uuid::Uuid;

use crate::models::user::{User, UserDto};

pub async fn find_by_id(db: &PgPool, user_id: Uuid) -> anyhow::Result<Option<User>> {
    sqlx::query_as!(
        User,
        r#"SELECT id, username, email, display_name, avatar_url,
                  password_hash, is_active, created_at, updated_at
           FROM users WHERE id = $1 AND is_active = TRUE"#,
        user_id
    )
    .fetch_optional(db)
    .await
    .context("find_by_id failed")
}

pub async fn find_by_email(db: &PgPool, email: &str) -> anyhow::Result<Option<User>> {
    sqlx::query_as!(
        User,
        r#"SELECT id, username, email, display_name, avatar_url,
                  password_hash, is_active, created_at, updated_at
           FROM users WHERE email = $1 AND is_active = TRUE"#,
        email
    )
    .fetch_optional(db)
    .await
    .context("find_by_email failed")
}

pub async fn create(
    db: &PgPool,
    username: &str,
    email: &str,
    display_name: &str,
    password_hash: &str,
) -> anyhow::Result<User> {
    sqlx::query_as!(
        User,
        r#"INSERT INTO users (username, email, display_name, password_hash)
           VALUES ($1, $2, $3, $4)
           RETURNING id, username, email, display_name, avatar_url,
                     password_hash, is_active, created_at, updated_at"#,
        username,
        email,
        display_name,
        password_hash,
    )
    .fetch_one(db)
    .await
    .context("create user failed")
}

pub async fn update_profile(
    db: &PgPool,
    user_id: Uuid,
    display_name: Option<&str>,
    avatar_url: Option<&str>,
) -> anyhow::Result<User> {
    sqlx::query_as!(
        User,
        r#"UPDATE users
           SET display_name = COALESCE($2, display_name),
               avatar_url   = COALESCE($3, avatar_url)
           WHERE id = $1
           RETURNING id, username, email, display_name, avatar_url,
                     password_hash, is_active, created_at, updated_at"#,
        user_id,
        display_name,
        avatar_url,
    )
    .fetch_one(db)
    .await
    .context("update profile failed")
}

pub async fn search(db: &PgPool, query: &str, limit: i64) -> anyhow::Result<Vec<UserDto>> {
    let pattern = format!("%{query}%");
    let users = sqlx::query_as!(
        User,
        r#"SELECT id, username, email, display_name, avatar_url,
                  password_hash, is_active, created_at, updated_at
           FROM users
           WHERE is_active = TRUE
             AND (username ILIKE $1 OR display_name ILIKE $1)
           ORDER BY display_name
           LIMIT $2"#,
        pattern,
        limit,
    )
    .fetch_all(db)
    .await
    .context("search users failed")?;

    Ok(users.into_iter().map(UserDto::from).collect())
}

pub async fn email_exists(db: &PgPool, email: &str) -> anyhow::Result<bool> {
    let row = sqlx::query_scalar!("SELECT EXISTS(SELECT 1 FROM users WHERE email = $1)", email)
        .fetch_one(db)
        .await
        .context("email_exists failed")?;
    Ok(row.unwrap_or(false))
}

pub async fn username_exists(db: &PgPool, username: &str) -> anyhow::Result<bool> {
    let row =
        sqlx::query_scalar!("SELECT EXISTS(SELECT 1 FROM users WHERE username = $1)", username)
            .fetch_one(db)
            .await
            .context("username_exists failed")?;
    Ok(row.unwrap_or(false))
}
