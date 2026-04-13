import { useEffect, useRef, useCallback } from 'react';
import { useAuthStore } from '../store/authStore';
import { useChatStore } from '../store/chatStore';
import type { ServerEvent, ClientEvent } from '../types/ws';

const WS_URL = (import.meta as { env?: { VITE_WS_URL?: string } }).env?.VITE_WS_URL
  ?? 'ws://localhost:8080/ws';
const PING_INTERVAL_MS = 30_000;
const PONG_TIMEOUT_MS = 10_000;
const MAX_BACKOFF_MS = 30_000;

interface UseWebSocketOptions {
  onOpen?: () => void;
  onClose?: () => void;
}

export function useWebSocket(options: UseWebSocketOptions = {}) {
  const wsRef = useRef<WebSocket | null>(null);
  const reconnectDelay = useRef(1000);
  const pingTimerRef = useRef<ReturnType<typeof setInterval> | null>(null);
  const pongTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const mountedRef = useRef(true);

  const { accessToken } = useAuthStore();
  const { addMessage, setTyping, markRead } = useChatStore();

  const send = useCallback((event: ClientEvent) => {
    if (wsRef.current?.readyState === WebSocket.OPEN) {
      wsRef.current.send(JSON.stringify(event));
    }
  }, []);

  const clearPingTimers = () => {
    if (pingTimerRef.current) clearInterval(pingTimerRef.current);
    if (pongTimerRef.current) clearTimeout(pongTimerRef.current);
  };

  const connect = useCallback(() => {
    if (!accessToken || !mountedRef.current) return;

    const url = `${WS_URL}`;
    const ws = new WebSocket(url);
    wsRef.current = ws;

    ws.onopen = () => {
      reconnectDelay.current = 1000; // reset backoff
      options.onOpen?.();

      // Start heartbeat
      pingTimerRef.current = setInterval(() => {
        send({ type: 'ping' });
        pongTimerRef.current = setTimeout(() => {
          ws.close(); // no pong received — force reconnect
        }, PONG_TIMEOUT_MS);
      }, PING_INTERVAL_MS);
    };

    ws.onmessage = (e) => {
      let event: ServerEvent;
      try {
        event = JSON.parse(e.data as string) as ServerEvent;
      } catch {
        return;
      }

      switch (event.type) {
        case 'pong':
          if (pongTimerRef.current) clearTimeout(pongTimerRef.current);
          break;

        case 'new_message':
          addMessage(event.payload);
          break;

        case 'messages_read':
          markRead(event.payload.conversation_id, event.payload.user_id);
          break;

        case 'user_typing':
          setTyping(event.payload.conversation_id, event.payload.user_id, true);
          break;

        case 'user_stopped_typing':
          setTyping(event.payload.conversation_id, event.payload.user_id, false);
          break;

        case 'error':
          console.error('WS server error:', event.payload);
          break;
      }
    };

    ws.onclose = () => {
      clearPingTimers();
      options.onClose?.();
      if (!mountedRef.current) return;

      // Exponential backoff reconnect
      setTimeout(connect, reconnectDelay.current);
      reconnectDelay.current = Math.min(reconnectDelay.current * 2, MAX_BACKOFF_MS);
    };

    ws.onerror = () => {
      ws.close();
    };
  }, [accessToken, addMessage, setTyping, markRead, send, options]);

  useEffect(() => {
    mountedRef.current = true;
    connect();

    return () => {
      mountedRef.current = false;
      clearPingTimers();
      wsRef.current?.close();
    };
  }, [connect]);

  return { send };
}
