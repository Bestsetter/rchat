import { apiClient } from './client';
import type { Conversation, ConversationSummary, ConversationType } from '../types/conversation';

export const conversationsApi = {
  list: () =>
    apiClient.get<{ conversations: ConversationSummary[] }>('/conversations'),

  get: (id: string) =>
    apiClient.get<{ conversation: Conversation }>(`/conversations/${id}`),

  create: (data: {
    type: ConversationType;
    member_ids: string[];
    name?: string;
  }) => apiClient.post<{ id: string }>('/conversations', data),

  addMembers: (id: string, user_ids: string[]) =>
    apiClient.post(`/conversations/${id}/members`, { user_ids }),

  removeMember: (id: string, userId: string) =>
    apiClient.delete(`/conversations/${id}/members/${userId}`),
};
