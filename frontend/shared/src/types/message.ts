export type MessageType = 'text' | 'image' | 'file' | 'audio' | 'video' | 'system';

export interface Message {
  id: string;
  conversation_id: string;
  sender_id: string;
  type: MessageType;
  content: string | null;
  file_key: string | null;
  file_meta: Record<string, unknown> | null;
  reply_to_id: string | null;
  created_at: string;
}
