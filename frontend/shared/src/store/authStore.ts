import { create } from 'zustand';
import { persist } from 'zustand/middleware';
import type { User } from '../types/user';

interface AuthState {
  user: User | null;
  accessToken: string | null;
  refreshToken: string | null;
  refreshJti: string | null;

  setAuth: (user: User, accessToken: string, refreshToken: string, jti: string) => void;
  setAccessToken: (token: string) => void;
  logout: () => void;
  isAuthenticated: () => boolean;
}

export const useAuthStore = create<AuthState>()(
  persist(
    (set, get) => ({
      user: null,
      accessToken: null,
      refreshToken: null,
      refreshJti: null,

      setAuth: (user, accessToken, refreshToken, jti) => {
        // Also keep in localStorage for the axios interceptor
        localStorage.setItem('access_token', accessToken);
        localStorage.setItem('refresh_token', refreshToken);
        localStorage.setItem('user_id', user.id);
        localStorage.setItem('refresh_jti', jti);
        set({ user, accessToken, refreshToken, refreshJti: jti });
      },

      setAccessToken: (token) => {
        localStorage.setItem('access_token', token);
        set({ accessToken: token });
      },

      logout: () => {
        localStorage.clear();
        set({ user: null, accessToken: null, refreshToken: null, refreshJti: null });
      },

      isAuthenticated: () => get().accessToken !== null && get().user !== null,
    }),
    {
      name: 'rchat-auth',
      partialize: (state) => ({
        user: state.user,
        accessToken: state.accessToken,
        refreshToken: state.refreshToken,
        refreshJti: state.refreshJti,
      }),
    },
  ),
);
