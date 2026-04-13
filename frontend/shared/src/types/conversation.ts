import type { User } from './user';

export type ConversationType = 'direct' | 'group';

export interface LastMessagePreview {
  id: string;
  content: string | null;
  sender_id: string;
  created_at: string;
}

export interface ConversationSummary {
  id: string;
  type: ConversationType;
  name: string | null;
  avatar_url: string | null;
  unread_count: number;
  last_message: LastMessagePreview | null;
  updated_at: string;
}

export interface ConversationMember {
  user: User;
  role: 'owner' | 'admin' | 'member';
  joined_at: string;
  last_read_at: string | null;
}

export interface Conversation {
  id: string;
  type: ConversationType;
  name: string | null;
  avatar_url: string | null;
  created_by: string;
  members: ConversationMember[];
  created_at: string;
  updated_at: string;
}
