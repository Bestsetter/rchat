CREATE TYPE message_type AS ENUM ('text', 'image', 'file', 'audio', 'video', 'system');

CREATE TABLE messages (
    id              UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    conversation_id UUID         NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
    sender_id       UUID         NOT NULL REFERENCES users(id),
    type            message_type NOT NULL DEFAULT 'text',
    content         TEXT,
    file_key        TEXT,
    file_meta       JSONB,
    reply_to_id     UUID         REFERENCES messages(id),
    is_deleted      BOOLEAN      NOT NULL DEFAULT FALSE,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- Cursor-based pagination index: fetch messages before a given timestamp for a conversation
CREATE INDEX idx_messages_conv_created
    ON messages(conversation_id, created_at DESC)
    WHERE is_deleted = FALSE;
