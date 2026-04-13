use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use anyhow::Context;
use fred::prelude::*;
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;
use uuid::Uuid;

use crate::models::message::MessageDto;

// ── WS event types ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum WsEvent {
    Pong,
    MessageAck {
        request_id: String,
        message_id: Uuid,
        created_at: chrono::DateTime<chrono::Utc>,
    },
    NewMessage(MessageDto),
    MessagesRead {
        conversation_id: Uuid,
        user_id: Uuid,
    },
    UserTyping {
        conversation_id: Uuid,
        user_id: Uuid,
    },
    UserStoppedTyping {
        conversation_id: Uuid,
        user_id: Uuid,
    },
    MemberJoined {
        conversation_id: Uuid,
        user_id: Uuid,
    },
    MemberLeft {
        conversation_id: Uuid,
        user_id: Uuid,
    },
    Error {
        code: String,
        message: String,
    },
}

// ── PubSubHub ────────────────────────────────────────────────────────────────

const BROADCAST_CAPACITY: usize = 256;

type ChannelMap = HashMap<String, broadcast::Sender<WsEvent>>;

/// In-process registry mapping Redis channel names → tokio broadcast senders.
/// A single background task subscribes to Redis and fans events out.
pub struct PubSubHub {
    redis_url: String,
    channels: Arc<Mutex<ChannelMap>>,
    // For publishing (separate from subscriber client)
    publisher: Arc<Mutex<Option<RedisPool>>>,
}

impl PubSubHub {
    pub fn new(redis_url: String) -> Self {
        Self {
            redis_url,
            channels: Arc::new(Mutex::new(HashMap::new())),
            publisher: Arc::new(Mutex::new(None)),
        }
    }

    /// Initialize publisher pool and start the subscriber background task
    pub async fn start(&self) -> anyhow::Result<()> {
        // Publisher pool (for PUBLISH commands)
        let pub_config = RedisConfig::from_url(&self.redis_url)
            .context("invalid Redis URL")?;
        let pub_pool = RedisPool::new(pub_config, None, None, None, 2)
            .context("failed to create publisher pool")?;
        pub_pool.connect();
        pub_pool.wait_for_connect().await.context("publisher connect failed")?;
        *self.publisher.lock().unwrap() = Some(pub_pool);

        // Subscriber client
        let sub_config = RedisConfig::from_url(&self.redis_url)
            .context("invalid Redis URL")?;
        let sub_client = SubscriberClient::new(sub_config, None, None, None);
        sub_client.connect();
        sub_client.wait_for_connect().await.context("subscriber connect failed")?;

        // Subscribe to pattern "conv:*" to catch all conversation channels
        sub_client
            .psubscribe("conv:*")
            .await
            .context("psubscribe failed")?;

        let channels = Arc::clone(&self.channels);

        tokio::spawn(async move {
            let mut message_stream = sub_client.message_rx();
            loop {
                match message_stream.recv().await {
                    Ok(msg) => {
                        let channel = msg.channel.to_string();
                        let payload = match msg.value.as_str() {
                            Some(s) => s.to_string(),
                            None => continue,
                        };

                        let event: WsEvent = match serde_json::from_str(&payload) {
                            Ok(e) => e,
                            Err(e) => {
                                tracing::warn!("failed to deserialize WsEvent on {channel}: {e}");
                                continue;
                            }
                        };

                        let sender = {
                            channels.lock().unwrap().get(&channel).cloned()
                        };

                        if let Some(sender) = sender {
                            // Ignore send errors (no receivers = channel is idle)
                            let _ = sender.send(event);
                        }
                    }
                    Err(e) => {
                        tracing::error!("pubsub message_rx error: {e}");
                        break;
                    }
                }
            }
        });

        Ok(())
    }

    /// Get or create a broadcast sender for a Redis channel.
    /// WS handler tasks call this to get a receiver to listen on.
    pub fn subscribe(&self, channel: &str) -> broadcast::Receiver<WsEvent> {
        let mut map = self.channels.lock().unwrap();
        let sender = map
            .entry(channel.to_string())
            .or_insert_with(|| broadcast::channel(BROADCAST_CAPACITY).0);
        sender.subscribe()
    }

    /// Publish a WsEvent to a Redis channel (fans out to all subscribers)
    pub async fn publish(&self, channel: &str, event: &WsEvent) -> anyhow::Result<()> {
        let payload = serde_json::to_string(event).context("serialize WsEvent failed")?;

        let pool = {
            self.publisher
                .lock()
                .unwrap()
                .clone()
                .ok_or_else(|| anyhow::anyhow!("publisher not initialized"))?
        };

        pool.publish::<i64, _, _>(channel, payload)
            .await
            .context("PUBLISH failed")?;

        Ok(())
    }
}
