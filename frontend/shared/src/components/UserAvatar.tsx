import React from 'react';
import type { User } from '../types/user';

interface Props {
  user: Pick<User, 'display_name' | 'avatar_url'>;
  size?: 'sm' | 'md' | 'lg';
}

const SIZES = {
  sm: 'w-8 h-8 text-xs',
  md: 'w-10 h-10 text-sm',
  lg: 'w-14 h-14 text-base',
};

export function UserAvatar({ user, size = 'md' }: Props) {
  const initials = user.display_name
    .split(' ')
    .map((w) => w[0])
    .slice(0, 2)
    .join('')
    .toUpperCase();

  const cls = `${SIZES[size]} rounded-full flex items-center justify-center font-semibold text-white bg-indigo-500 flex-shrink-0`;

  if (user.avatar_url) {
    return (
      <img
        src={user.avatar_url}
        alt={user.display_name}
        className={`${cls} object-cover`}
      />
    );
  }

  return <div className={cls}>{initials}</div>;
}
