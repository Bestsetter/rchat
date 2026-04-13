import React, { useState, useRef, useCallback } from 'react';
import type { ClientEvent } from '../types/ws';

interface Props {
  conversationId: string;
  onSend: (event: ClientEvent) => void;
  disabled?: boolean;
}

export function MessageInput({ conversationId, onSend, disabled }: Props) {
  const [content, setContent] = useState('');
  const typingTimeoutRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const isTypingRef = useRef(false);

  const sendTypingStop = useCallback(() => {
    if (isTypingRef.current) {
      isTypingRef.current = false;
      onSend({ type: 'typing_stop', payload: { conversation_id: conversationId } });
    }
  }, [conversationId, onSend]);

  function handleChange(e: React.ChangeEvent<HTMLTextAreaElement>) {
    setContent(e.target.value);

    // Typing indicator logic
    if (!isTypingRef.current) {
      isTypingRef.current = true;
      onSend({ type: 'typing_start', payload: { conversation_id: conversationId } });
    }
    if (typingTimeoutRef.current) clearTimeout(typingTimeoutRef.current);
    typingTimeoutRef.current = setTimeout(sendTypingStop, 2000);
  }

  function handleKeyDown(e: React.KeyboardEvent<HTMLTextAreaElement>) {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      submit();
    }
  }

  function submit() {
    const trimmed = content.trim();
    if (!trimmed || disabled) return;

    onSend({
      type: 'send_message',
      payload: {
        conversation_id: conversationId,
        content: trimmed,
        request_id: crypto.randomUUID(),
      },
    });
    setContent('');
    sendTypingStop();
  }

  return (
    <div className="px-4 py-3 border-t border-gray-200 bg-white flex items-end gap-3">
      <textarea
        className="flex-1 resize-none border border-gray-300 rounded-xl px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-indigo-400 max-h-32"
        rows={1}
        placeholder="Type a message…"
        value={content}
        onChange={handleChange}
        onKeyDown={handleKeyDown}
        disabled={disabled}
      />
      <button
        onClick={submit}
        disabled={!content.trim() || disabled}
        className="bg-indigo-500 hover:bg-indigo-600 disabled:opacity-40 text-white rounded-xl px-4 py-2 text-sm font-medium transition-colors"
      >
        Send
      </button>
    </div>
  );
}
