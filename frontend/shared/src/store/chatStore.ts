import { create } from 'zustand';
import { immer } from 'zustand/middleware/immer';
import type { ConversationSummary } from '../types/conversation';
import type { Message } from '../types/message';

interface ChatState {
  conversations: Record<string, ConversationSummary>;
  conversationOrder: string[]; // IDs in display order (most recent first)
  activeConversationId: string | null;
  messagesByConversation: Record<string, Message[]>;
  typingUsers: Record<string, Set<string>>; // conv_id → Set<user_id>
  hasMoreByConversation: Record<string, boolean>;

  // Actions
  setConversations: (convs: ConversationSummary[]) => void;
  setActiveConversation: (id: string | null) => void;
  addMessage: (msg: Message) => void;
  prependMessages: (convId: string, msgs: Message[], hasMore: boolean) => void;
  setTyping: (convId: string, userId: string, isTyping: boolean) => void;
  markRead: (convId: string, userId: string) => void;
  decrementUnread: (convId: string) => void;
  updateConversationLastMessage: (msg: Message) => void;
}

export const useChatStore = create<ChatState>()(
  immer((set) => ({
    conversations: {},
    conversationOrder: [],
    activeConversationId: null,
    messagesByConversation: {},
    typingUsers: {},
    hasMoreByConversation: {},

    setConversations: (convs) =>
      set((state) => {
        state.conversations = {};
        state.conversationOrder = [];
        for (const c of convs) {
          state.conversations[c.id] = c;
          state.conversationOrder.push(c.id);
        }
      }),

    setActiveConversation: (id) =>
      set((state) => {
        state.activeConversationId = id;
        // Reset unread when switching to a conversation
        if (id && state.conversations[id]) {
          state.conversations[id].unread_count = 0;
        }
      }),

    addMessage: (msg) =>
      set((state) => {
        const convId = msg.conversation_id;
        if (!state.messagesByConversation[convId]) {
          state.messagesByConversation[convId] = [];
        }
        // Avoid duplicates (e.g. from REST + WS)
        const exists = state.messagesByConversation[convId].some((m) => m.id === msg.id);
        if (!exists) {
          state.messagesByConversation[convId].push(msg);
        }
        // Update conversation preview
        if (state.conversations[convId]) {
          state.conversations[convId].last_message = {
            id: msg.id,
            content: msg.content,
            sender_id: msg.sender_id,
            created_at: msg.created_at,
          };
          // Bump to top
          const idx = state.conversationOrder.indexOf(convId);
          if (idx > 0) {
            state.conversationOrder.splice(idx, 1);
            state.conversationOrder.unshift(convId);
          }
        }
      }),

    prependMessages: (convId, msgs, hasMore) =>
      set((state) => {
        const existing = state.messagesByConversation[convId] ?? [];
        const existingIds = new Set(existing.map((m) => m.id));
        const newMsgs = msgs.filter((m) => !existingIds.has(m.id));
        state.messagesByConversation[convId] = [...newMsgs, ...existing];
        state.hasMoreByConversation[convId] = hasMore;
      }),

    setTyping: (convId, userId, isTyping) =>
      set((state) => {
        if (!state.typingUsers[convId]) {
          state.typingUsers[convId] = new Set();
        }
        if (isTyping) {
          state.typingUsers[convId].add(userId);
        } else {
          state.typingUsers[convId].delete(userId);
        }
      }),

    markRead: (convId, _userId) =>
      set((state) => {
        if (state.conversations[convId]) {
          state.conversations[convId].unread_count = 0;
        }
      }),

    decrementUnread: (convId) =>
      set((state) => {
        if (state.conversations[convId]) {
          const prev = state.conversations[convId].unread_count;
          state.conversations[convId].unread_count = Math.max(0, prev - 1);
        }
      }),

    updateConversationLastMessage: (msg) =>
      set((state) => {
        const conv = state.conversations[msg.conversation_id];
        if (conv) {
          conv.last_message = {
            id: msg.id,
            content: msg.content,
            sender_id: msg.sender_id,
            created_at: msg.created_at,
          };
        }
      }),
  })),
);
