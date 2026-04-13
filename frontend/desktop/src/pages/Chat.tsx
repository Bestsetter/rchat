import React, { useEffect } from 'react';
import { useNavigate } from 'react-router-dom';
import {
  useAuthStore, useChatStore, useWebSocket, useMessages,
  ConversationList, MessageList, MessageInput,
  conversationsApi, authApi,
} from '@rchat/shared';

export function Chat() {
  const navigate = useNavigate();
  const { user, logout, refreshToken, refreshJti } = useAuthStore();
  const { activeConversationId, setConversations } = useChatStore();
  const { send } = useWebSocket();
  const { messages, hasMore, loadMore, loading } = useMessages(activeConversationId);

  useEffect(() => {
    conversationsApi.list().then(({ data }) => setConversations(data.conversations));
  }, [setConversations]);

  async function handleLogout() {
    try {
      if (refreshToken && refreshJti) {
        await authApi.logout({ refresh_token: refreshToken, jti: refreshJti });
      }
    } finally {
      logout();
      navigate('/login');
    }
  }

  return (
    <div className="flex h-full">
      <div className="flex flex-col w-72 border-r border-gray-200 bg-white">
        <div className="flex items-center justify-between px-4 py-3 border-b border-gray-100">
          <div>
            <p className="text-sm font-semibold text-gray-900">{user?.display_name}</p>
            <p className="text-xs text-gray-500">@{user?.username}</p>
          </div>
          <button onClick={handleLogout} className="text-xs text-gray-400 hover:text-red-500 transition-colors">
            Sign out
          </button>
        </div>
        <ConversationList />
      </div>
      {activeConversationId ? (
        <div className="flex flex-col flex-1">
          <MessageList messages={messages} hasMore={hasMore} onLoadMore={loadMore} isLoading={loading} />
          <MessageInput conversationId={activeConversationId} onSend={send} />
        </div>
      ) : (
        <div className="flex-1 flex items-center justify-center text-gray-400">
          <p className="text-sm">Select a conversation to start chatting</p>
        </div>
      )}
    </div>
  );
}
