import React, { useEffect, useRef } from 'react';
import type { Message } from '../types/message';
import { useAuthStore } from '../store/authStore';

interface Props {
  messages: Message[];
  hasMore: boolean;
  onLoadMore: () => void;
  isLoading?: boolean;
}

export function MessageList({ messages, hasMore, onLoadMore, isLoading }: Props) {
  const { user } = useAuthStore();
  const bottomRef = useRef<HTMLDivElement>(null);
  const topRef = useRef<HTMLDivElement>(null);

  // Scroll to bottom on new messages
  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: 'smooth' });
  }, [messages.length]);

  // Infinite scroll upward (load more)
  useEffect(() => {
    const el = topRef.current;
    if (!el || !hasMore) return;
    const observer = new IntersectionObserver(
      ([entry]) => { if (entry.isIntersecting) onLoadMore(); },
      { threshold: 0.1 },
    );
    observer.observe(el);
    return () => observer.disconnect();
  }, [hasMore, onLoadMore]);

  return (
    <div className="flex-1 overflow-y-auto px-4 py-4 flex flex-col gap-1">
      {hasMore && (
        <div ref={topRef} className="text-center py-2">
          {isLoading ? (
            <span className="text-xs text-gray-400">Loading...</span>
          ) : null}
        </div>
      )}
      {messages.map((msg) => {
        const isMine = msg.sender_id === user?.id;
        return (
          <div
            key={msg.id}
            className={`flex ${isMine ? 'justify-end' : 'justify-start'}`}
          >
            <div
              className={`max-w-[70%] px-3 py-2 rounded-2xl text-sm break-words ${
                isMine
                  ? 'bg-indigo-500 text-white rounded-br-sm'
                  : 'bg-gray-100 text-gray-900 rounded-bl-sm'
              }`}
            >
              <p>{msg.content}</p>
              <p className={`text-[10px] mt-1 ${isMine ? 'text-indigo-200' : 'text-gray-400'} text-right`}>
                {formatTime(msg.created_at)}
              </p>
            </div>
          </div>
        );
      })}
      <div ref={bottomRef} />
    </div>
  );
}

function formatTime(iso: string): string {
  return new Date(iso).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
}
