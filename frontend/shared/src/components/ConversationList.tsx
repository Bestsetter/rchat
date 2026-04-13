import React from 'react';
import { useChatStore } from '../store/chatStore';
import { UserAvatar } from './UserAvatar';
import { useAuthStore } from '../store/authStore';

interface Props {
  onSelect?: (id: string) => void;
}

export function ConversationList({ onSelect }: Props) {
  const { conversations, conversationOrder, activeConversationId, setActiveConversation } =
    useChatStore();
  const { user } = useAuthStore();

  function handleSelect(id: string) {
    setActiveConversation(id);
    onSelect?.(id);
  }

  return (
    <aside className="w-72 border-r border-gray-200 flex flex-col bg-white h-full">
      <div className="px-4 py-3 border-b border-gray-100">
        <h2 className="font-semibold text-gray-800">Messages</h2>
      </div>
      <ul className="flex-1 overflow-y-auto">
        {conversationOrder.map((id) => {
          const conv = conversations[id];
          if (!conv) return null;
          const isActive = activeConversationId === id;
          const displayName =
            conv.type === 'group' ? (conv.name ?? 'Group') : 'Direct Message';

          return (
            <li
              key={id}
              className={`flex items-center gap-3 px-4 py-3 cursor-pointer hover:bg-gray-50 transition-colors ${
                isActive ? 'bg-indigo-50' : ''
              }`}
              onClick={() => handleSelect(id)}
            >
              <UserAvatar
                user={{ display_name: displayName, avatar_url: conv.avatar_url }}
                size="md"
              />
              <div className="flex-1 min-w-0">
                <div className="flex items-center justify-between">
                  <span className="font-medium text-gray-900 truncate text-sm">
                    {displayName}
                  </span>
                  {conv.last_message && (
                    <span className="text-xs text-gray-400 ml-2 flex-shrink-0">
                      {formatTime(conv.last_message.created_at)}
                    </span>
                  )}
                </div>
                <p className="text-xs text-gray-500 truncate mt-0.5">
                  {conv.last_message?.content ?? 'No messages yet'}
                </p>
              </div>
              {conv.unread_count > 0 && (
                <span className="bg-indigo-500 text-white text-xs rounded-full w-5 h-5 flex items-center justify-center flex-shrink-0">
                  {conv.unread_count > 9 ? '9+' : conv.unread_count}
                </span>
              )}
            </li>
          );
        })}
      </ul>
    </aside>
  );
}

function formatTime(iso: string): string {
  const date = new Date(iso);
  const now = new Date();
  const isToday = date.toDateString() === now.toDateString();
  if (isToday) {
    return date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  }
  return date.toLocaleDateString([], { month: 'short', day: 'numeric' });
}
