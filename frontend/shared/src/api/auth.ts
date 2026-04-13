import { apiClient } from './client';
import type { User } from '../types/user';

export interface LoginResponse {
  access_token: string;
  refresh_token: string;
  expires_in: number;
  user: User;
}

export interface RefreshResponse {
  access_token: string;
  expires_in: number;
}

export const authApi = {
  register: (data: {
    username: string;
    email: string;
    password: string;
    display_name: string;
  }) => apiClient.post<{ user: User }>('/auth/register', data),

  login: (data: { email: string; password: string }) =>
    apiClient.post<LoginResponse>('/auth/login', data),

  logout: (data: { refresh_token: string; jti: string }) =>
    apiClient.post('/auth/logout', data),
};
