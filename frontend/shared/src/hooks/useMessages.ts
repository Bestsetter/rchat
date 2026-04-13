import { useState, useCallback, useEffect } from 'react';
import { messagesApi } from '../api/messages';
import { useChatStore } from '../store/chatStore';

export function useMessages(conversationId: string | null) {
  const { messagesByConversation, hasMoreByConversation, prependMessages } = useChatStore();
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const messages = conversationId ? (messagesByConversation[conversationId] ?? []) : [];
  const hasMore = conversationId ? (hasMoreByConversation[conversationId] ?? true) : false;

  const loadMessages = useCallback(
    async (cursor?: string) => {
      if (!conversationId || loading) return;
      setLoading(true);
      setError(null);
      try {
        const { data } = await messagesApi.list(conversationId, {
          before: cursor,
          limit: 50,
        });
        prependMessages(conversationId, data.messages, data.has_more);
      } catch {
        setError('Failed to load messages');
      } finally {
        setLoading(false);
      }
    },
    [conversationId, loading, prependMessages],
  );

  // Load initial messages when conversation changes
  useEffect(() => {
    if (conversationId && messages.length === 0) {
      loadMessages();
    }
  }, [conversationId]); // eslint-disable-line react-hooks/exhaustive-deps

  const loadMore = useCallback(() => {
    if (!hasMore || messages.length === 0) return;
    const oldest = messages[0];
    loadMessages(oldest.id); // use id as cursor proxy — server uses created_at+id
  }, [hasMore, messages, loadMessages]);

  return { messages, loading, error, hasMore, loadMore };
}
