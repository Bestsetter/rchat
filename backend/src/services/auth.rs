use anyhow::{anyhow, Context};
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use chrono::Utc;
use fred::prelude::*;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use rand::Rng;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::config::JwtConfig;

// ── JWT Claims ──────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,  // user_id (UUID string)
    pub jti: String,  // JWT ID — used for revocation
    pub exp: i64,
    pub iat: i64,
}

// ── Password hashing ────────────────────────────────────────────────────────

pub fn hash_password(password: &str) -> anyhow::Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| anyhow!("password hash failed: {e}"))?;
    Ok(hash.to_string())
}

pub fn verify_password(password: &str, hash: &str) -> anyhow::Result<bool> {
    let parsed_hash = PasswordHash::new(hash).map_err(|e| anyhow!("invalid hash: {e}"))?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok())
}

// ── JWT ─────────────────────────────────────────────────────────────────────

pub fn issue_access_token(user_id: Uuid, config: &JwtConfig) -> anyhow::Result<(String, String)> {
    let jti = Uuid::new_v4().to_string();
    let now = Utc::now().timestamp();
    let claims = Claims {
        sub: user_id.to_string(),
        jti: jti.clone(),
        exp: now + config.access_token_expiry_secs as i64,
        iat: now,
    };
    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.secret.as_bytes()),
    )
    .context("failed to encode JWT")?;
    Ok((token, jti))
}

pub fn verify_access_token(token: &str, config: &JwtConfig) -> anyhow::Result<Claims> {
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(config.secret.as_bytes()),
        &Validation::default(),
    )
    .context("invalid access token")?;
    Ok(token_data.claims)
}

// ── Refresh tokens (opaque, stored in Redis) ────────────────────────────────

/// Generate a random 256-bit hex refresh token
pub fn generate_refresh_token() -> String {
    let bytes: [u8; 32] = rand::thread_rng().gen();
    hex::encode(bytes)
}

fn refresh_key(user_id: Uuid, jti: &str) -> String {
    format!("refresh:{user_id}:{jti}")
}

fn denylist_key(jti: &str) -> String {
    format!("denylist:{jti}")
}

pub async fn store_refresh_token(
    redis: &RedisPool,
    user_id: Uuid,
    jti: &str,
    token: &str,
    expiry_secs: u64,
) -> anyhow::Result<()> {
    redis
        .set(
            refresh_key(user_id, jti),
            token,
            Some(Expiration::EX(expiry_secs as i64)),
            None,
            false,
        )
        .await
        .context("failed to store refresh token")?;
    Ok(())
}

pub async fn validate_refresh_token(
    redis: &RedisPool,
    user_id: Uuid,
    jti: &str,
    token: &str,
) -> anyhow::Result<bool> {
    let stored: Option<String> = redis
        .get(refresh_key(user_id, jti))
        .await
        .context("failed to get refresh token")?;
    Ok(stored.as_deref() == Some(token))
}

pub async fn revoke_refresh_token(
    redis: &RedisPool,
    user_id: Uuid,
    jti: &str,
) -> anyhow::Result<()> {
    redis
        .del::<i64, _>(refresh_key(user_id, jti))
        .await
        .context("failed to delete refresh token")?;
    Ok(())
}

pub async fn denylist_access_token(
    redis: &RedisPool,
    jti: &str,
    remaining_secs: i64,
) -> anyhow::Result<()> {
    if remaining_secs > 0 {
        redis
            .set(
                denylist_key(jti),
                "1",
                Some(Expiration::EX(remaining_secs)),
                None,
                false,
            )
            .await
            .context("failed to denylist token")?;
    }
    Ok(())
}

pub async fn is_token_denylisted(redis: &RedisPool, jti: &str) -> anyhow::Result<bool> {
    let exists: bool = redis
        .exists(denylist_key(jti))
        .await
        .context("failed to check denylist")?;
    Ok(exists)
}
