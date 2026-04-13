# 🦀 rchat

> 以 Rust 為核心打造的即時通訊系統，支援一對一與群組聊天，可傳輸文字、圖片、影片、檔案與音訊。

---

## 目錄

- [專案簡介](#專案簡介)
- [功能特色](#功能特色)
- [系統架構](#系統架構)
- [技術棧](#技術棧)
- [目錄結構](#目錄結構)
- [環境需求](#環境需求)
- [快速開始](#快速開始)
- [開發指南](#開發指南)
- [開發路線圖](#開發路線圖)

---

## 專案簡介

rchat 是一個自架的即時通訊平台，後端以 Rust 實作，提供高效能、低延遲的 WebSocket 連線。前端採用 React，並透過 Tauri 同時支援網頁版與桌面版，共用同一套 UI 程式碼。

---

## 功能特色

- 💬 **一對一聊天** — 私訊、已讀回執
- 👥 **群組聊天** — 建立群組、管理成員
- 📎 **多媒體傳輸** — 文字 → 圖片 → 影片 → 檔案 → 音訊
- 🔔 **即時通知** — WebSocket 推播、桌面通知
- 🖥️ **跨平台** — Web + Desktop（Windows / macOS / Linux）

---

## 系統架構

```
┌─────────────────────────────────────────────────┐
│                  Client Layer                   │
│   Desktop (Tauri)  ·  Web (React)  ·  Mobile   │
└──────────┬──────────────────┬───────────────────┘
           │ REST API         │ WebSocket
┌──────────▼──────────────────▼───────────────────┐
│                 Backend Layer (Rust)             │
│  ┌─────────────┐ ┌──────────────┐ ┌───────────┐ │
│  │ axum HTTP   │ │  WS Server   │ │   File    │ │
│  │ API Server  │ │   (tokio +   │ │  Service  │ │
│  │             │ │tungstenite)  │ │           │ │
│  └─────────────┘ └──────────────┘ └───────────┘ │
└──────────────────────┬──────────────────────────┘
                       │ Redis Pub/Sub
┌──────────────────────▼──────────────────────────┐
│                  Data Layer                     │
│  ┌────────────┐  ┌──────────┐  ┌─────────────┐  │
│  │ PostgreSQL │  │  MinIO   │  │    Redis    │  │
│  │  (metadata)│  │ (files)  │  │  (cache /   │  │
│  │            │  │          │  │   queue)    │  │
│  └────────────┘  └──────────┘  └─────────────┘  │
└─────────────────────────────────────────────────┘
```

### 資料流

- **訊息收發** — Client → WS Server → Redis Pub/Sub → 廣播給群組所有成員
- **檔案上傳** — Client → HTTP API → MinIO（支援 chunked upload）
- **身份驗證** — JWT (access token + refresh token)，存於 Redis

---

## 技術棧

### Backend（Rust）

| 用途 | Crate |
|---|---|
| HTTP 框架 | `axum` |
| Async runtime | `tokio` |
| WebSocket | `tokio-tungstenite` |
| 資料庫 ORM | `sqlx` |
| Redis | `fred` |
| 序列化 | `serde` + `serde_json` |
| 身份驗證 | `jsonwebtoken` |
| 密碼 hash | `argon2` |
| 檔案儲存 | `aws-sdk-s3`（相容 MinIO）|
| 錯誤處理 | `thiserror` + `anyhow` |
| 設定管理 | `config` + `dotenvy` |
| 日誌 | `tracing` + `tracing-subscriber` |

### Frontend

| 平台 | 技術 |
|---|---|
| 桌面版 | Tauri + React + TypeScript |
| 網頁版 | React + TypeScript + Vite |
| 狀態管理 | Zustand |
| 樣式 | Tailwind CSS |

### 基礎設施

| 服務 | 技術 |
|---|---|
| 關聯式資料庫 | PostgreSQL |
| 快取 / 訊息佇列 | Redis |
| 物件儲存 | MinIO（S3-compatible）|
| 反向代理 | nginx + Let's Encrypt |
| 容器化 | Docker Compose |

---

## 目錄結構

```
rchat/
├── backend/                   # Rust 後端
│   ├── src/
│   │   ├── main.rs
│   │   ├── api/               # REST 路由 handler
│   │   ├── ws/                # WebSocket 連線管理
│   │   ├── services/          # 業務邏輯層
│   │   ├── models/            # 資料模型
│   │   └── config.rs
│   ├── migrations/            # SQLx 資料庫 migration
│   └── Cargo.toml
│
├── frontend/
│   ├── shared/                # 共用程式碼（Web + Desktop）
│   │   ├── components/        # React 元件
│   │   ├── hooks/             # Custom hooks
│   │   ├── store/             # Zustand 狀態
│   │   ├── api/               # API client
│   │   └── types/             # TypeScript 型別
│   │
│   ├── web/                   # 網頁版入口
│   │   ├── main.tsx
│   │   └── vite.config.ts
│   │
│   └── desktop/               # 桌面版（Tauri）
│       ├── src-tauri/         # Rust 系統功能
│       │   ├── src/main.rs
│       │   └── Cargo.toml
│       ├── main.tsx
│       └── tauri.conf.json
│
├── docker-compose.yml
├── docker-compose.dev.yml
├── .env.example
└── README.md
```

---

## 環境需求

- [Rust](https://rustup.rs/) >= 1.75
- [Node.js](https://nodejs.org/) >= 20
- [Docker](https://www.docker.com/) + Docker Compose
- [pnpm](https://pnpm.io/) >= 8（前端套件管理）

---

## 快速開始

### 1. 複製專案

```bash
git clone https://github.com/yourname/chat-app.git
cd chat-app
```

### 2. 設定環境變數

```bash
cp .env.example .env
# 編輯 .env，填入必要設定
```

### 3. 啟動基礎設施（PostgreSQL / Redis / MinIO）

```bash
docker compose -f docker-compose.dev.yml up -d
```

### 4. 執行資料庫 migration

```bash
cd backend
cargo install sqlx-cli
sqlx migrate run
```

### 5. 啟動後端

```bash
cd backend
cargo run
```

### 6. 啟動前端（網頁版）

```bash
cd frontend/web
pnpm install
pnpm dev
```

### 7. 啟動桌面版（Tauri）

```bash
cd frontend/desktop
pnpm install
pnpm tauri dev
```

---

## 開發指南

### 後端 API 規範

- REST API 基底路徑：`/api/v1`
- WebSocket 端點：`/ws`
- 所有請求需帶 `Authorization: Bearer <token>` header（公開端點除外）

### 跨平台判斷

桌面版與網頁版共用同一套 React，少數平台差異用 `isTauri()` 判斷：

```typescript
const isTauri = () => '__TAURI__' in window;
```

### 新增資料庫 migration

```bash
cd backend
sqlx migrate add <migration_name>
```

---

## 開發路線圖

| Phase | 內容 | 狀態 |
|---|---|---|
| 1 | 文字一對一聊天（WS + DB）| 🔲 規劃中 |
| 2 | 群組聊天（Redis Pub/Sub）| 🔲 規劃中 |
| 3 | 圖片 / 檔案傳輸（MinIO）| 🔲 規劃中 |
| 4 | 影片 / 音訊（chunked upload）| 🔲 規劃中 |
| 5 | 推播通知 / 已讀回執 | 🔲 規劃中 |

