use axum::{
    extract::{
        ws::{Message, WebSocket},
        State, WebSocketUpgrade,
    },
    response::Response,
};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;
use uuid::Uuid;

use crate::{
    errors::AppError,
    middleware::auth::AuthUser,
    services::{auth as auth_svc, conversation as conv_svc, message as msg_svc},
    state::AppState,
    ws::hub::WsEvent,
};

// ── Client → Server message types ───────────────────────────────────────────

#[derive(Debug, Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
enum ClientEvent {
    Ping,
    SendMessage {
        conversation_id: Uuid,
        content: String,
        reply_to_id: Option<Uuid>,
        request_id: String,
    },
    MarkRead {
        conversation_id: Uuid,
    },
    TypingStart {
        conversation_id: Uuid,
    },
    TypingStop {
        conversation_id: Uuid,
    },
}

// ── WS upgrade handler ───────────────────────────────────────────────────────

pub async fn ws_upgrade(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    auth: AuthUser,
) -> Response {
    ws.on_upgrade(move |socket| handle_socket(socket, state, auth))
}

// ── Per-connection task ───────────────────────────────────────────────────────

async fn handle_socket(socket: WebSocket, state: AppState, auth: AuthUser) {
    let user_id = auth.user_id;

    // Subscribe to all conversations this user is a member of
    let channel_names = get_user_channels(&state, user_id).await;
    let mut receivers: Vec<broadcast::Receiver<WsEvent>> = channel_names
        .iter()
        .map(|ch| state.pubsub.subscribe(ch))
        .collect();

    let (mut ws_sender, mut ws_receiver) = socket.split();

    // Merge all broadcast receivers into a single stream using a mpsc channel
    let (tx, mut rx) = tokio::sync::mpsc::channel::<WsEvent>(256);

    for mut recv in receivers.drain(..) {
        let tx2 = tx.clone();
        tokio::spawn(async move {
            loop {
                match recv.recv().await {
                    Ok(event) => {
                        if tx2.send(event).await.is_err() {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(n)) => {
                        tracing::warn!("WS receiver lagged by {n} messages for user {}", "?");
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        });
    }

    use axum::extract::ws::Message as WsMsg;
    use futures_util::{SinkExt, StreamExt};

    loop {
        tokio::select! {
            // Inbound: client → server
            msg = ws_receiver.next() => {
                match msg {
                    Some(Ok(WsMsg::Text(text))) => {
                        if let Err(e) = handle_client_event(&text, user_id, &state).await {
                            tracing::warn!("handle_client_event error: {e:#}");
                        }
                    }
                    Some(Ok(WsMsg::Close(_))) | None => break,
                    Some(Err(e)) => {
                        tracing::warn!("WS receive error: {e}");
                        break;
                    }
                    _ => {} // Binary, Ping, Pong frames — ignore
                }
            }
            // Outbound: server → client (from Redis pub/sub fan-out)
            event = rx.recv() => {
                match event {
                    Some(e) => {
                        let json = match serde_json::to_string(&e) {
                            Ok(s) => s,
                            Err(err) => {
                                tracing::warn!("serialize WsEvent failed: {err}");
                                continue;
                            }
                        };
                        if ws_sender.send(WsMsg::Text(json)).await.is_err() {
                            break; // client disconnected
                        }
                    }
                    None => break,
                }
            }
        }
    }

    tracing::debug!("WS connection closed for user {user_id}");
}

// ── Client event handlers ────────────────────────────────────────────────────

async fn handle_client_event(
    raw: &str,
    user_id: Uuid,
    state: &AppState,
) -> anyhow::Result<()> {
    let event: ClientEvent = serde_json::from_str(raw)?;

    match event {
        ClientEvent::Ping => {
            // Pong is sent via the outbound path — publish to the user's own channel
            // (simpler: send directly; but we keep the architecture consistent)
            // For now just log — the heartbeat loop in the frontend handles reconnects
        }

        ClientEvent::SendMessage {
            conversation_id,
            content,
            reply_to_id,
            request_id,
        } => {
            // Verify membership
            if !conv_svc::is_member(&state.db, conversation_id, user_id).await? {
                return Ok(());
            }

            let msg = msg_svc::send(
                &state.db,
                conversation_id,
                user_id,
                crate::models::message::MessageType::Text,
                Some(content),
                reply_to_id,
            )
            .await?;

            // Publish to all members
            let channel = format!("conv:{conversation_id}");
            state
                .pubsub
                .publish(&channel, &WsEvent::NewMessage(msg.clone()))
                .await?;

            // Ack back to sender (also via pub/sub so all their devices get it)
            state
                .pubsub
                .publish(
                    &channel,
                    &WsEvent::MessageAck {
                        request_id,
                        message_id: msg.id,
                        created_at: msg.created_at,
                    },
                )
                .await?;
        }

        ClientEvent::MarkRead { conversation_id } => {
            if !conv_svc::is_member(&state.db, conversation_id, user_id).await? {
                return Ok(());
            }
            conv_svc::mark_read(&state.db, conversation_id, user_id).await?;

            let channel = format!("conv:{conversation_id}");
            state
                .pubsub
                .publish(
                    &channel,
                    &WsEvent::MessagesRead {
                        conversation_id,
                        user_id,
                    },
                )
                .await?;
        }

        ClientEvent::TypingStart { conversation_id } => {
            if conv_svc::is_member(&state.db, conversation_id, user_id).await? {
                let channel = format!("conv:{conversation_id}");
                state
                    .pubsub
                    .publish(
                        &channel,
                        &WsEvent::UserTyping {
                            conversation_id,
                            user_id,
                        },
                    )
                    .await?;
            }
        }

        ClientEvent::TypingStop { conversation_id } => {
            if conv_svc::is_member(&state.db, conversation_id, user_id).await? {
                let channel = format!("conv:{conversation_id}");
                state
                    .pubsub
                    .publish(
                        &channel,
                        &WsEvent::UserStoppedTyping {
                            conversation_id,
                            user_id,
                        },
                    )
                    .await?;
            }
        }
    }

    Ok(())
}

// ── Helpers ──────────────────────────────────────────────────────────────────

async fn get_user_channels(state: &AppState, user_id: Uuid) -> Vec<String> {
    match sqlx::query_scalar!(
        "SELECT conversation_id FROM conversation_members WHERE user_id = $1",
        user_id
    )
    .fetch_all(&state.db)
    .await
    {
        Ok(ids) => ids.into_iter().map(|id| format!("conv:{id}")).collect(),
        Err(e) => {
            tracing::error!("failed to fetch user channels: {e}");
            vec![]
        }
    }
}
