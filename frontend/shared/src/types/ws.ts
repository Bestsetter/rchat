import type { Message } from './message';

// ── Client → Server ──────────────────────────────────────────────────────────

export type ClientEvent =
  | { type: 'ping' }
  | {
      type: 'send_message';
      payload: {
        conversation_id: string;
        content: string;
        type?: 'text';
        reply_to_id?: string;
        request_id: string;
      };
    }
  | { type: 'mark_read'; payload: { conversation_id: string } }
  | { type: 'typing_start'; payload: { conversation_id: string } }
  | { type: 'typing_stop'; payload: { conversation_id: string } };

// ── Server → Client ──────────────────────────────────────────────────────────

export type ServerEvent =
  | { type: 'pong' }
  | {
      type: 'message_ack';
      payload: { request_id: string; message_id: string; created_at: string };
    }
  | { type: 'new_message'; payload: Message }
  | {
      type: 'messages_read';
      payload: { conversation_id: string; user_id: string };
    }
  | {
      type: 'user_typing';
      payload: { conversation_id: string; user_id: string };
    }
  | {
      type: 'user_stopped_typing';
      payload: { conversation_id: string; user_id: string };
    }
  | {
      type: 'member_joined';
      payload: { conversation_id: string; user_id: string };
    }
  | {
      type: 'member_left';
      payload: { conversation_id: string; user_id: string };
    }
  | { type: 'error'; payload: { code: string; message: string } };
