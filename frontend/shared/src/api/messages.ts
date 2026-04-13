import { apiClient } from './client';
import type { Message } from '../types/message';

export interface MessagesResponse {
  messages: Message[];
  has_more: boolean;
  next_cursor: string | null;
}

export const messagesApi = {
  list: (conversationId: string, params?: { before?: string; limit?: number }) =>
    apiClient.get<MessagesResponse>(`/conversations/${conversationId}/messages`, {
      params,
    }),

  send: (
    conversationId: string,
    data: { content: string; reply_to_id?: string },
  ) =>
    apiClient.post<Message>(`/conversations/${conversationId}/messages`, data),

  delete: (conversationId: string, messageId: string) =>
    apiClient.delete(`/conversations/${conversationId}/messages/${messageId}`),

  markRead: (conversationId: string) =>
    apiClient.patch(`/conversations/${conversationId}/messages/read`),
};
