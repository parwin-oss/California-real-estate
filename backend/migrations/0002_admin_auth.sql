

CREATE TABLE IF NOT EXISTS admin_users (
id BIGSERIAL PRIMARY KEY,

email VARCHAR(254) NOT NULL UNIQUE,
password_hash TEXT NOT NULL,

is_active BOOLEAN NOT NULL DEFAULT TRUE,

created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

CONSTRAINT admin_users_email_not_empty
CHECK (length(trim(email)) > 0),

CONSTRAINT admin_users_password_hash_not_empty
CHECK (length(trim(password_hash)) > 0)
);

CREATE TABLE IF NOT EXISTS admin_sessions (
id BIGSERIAL PRIMARY KEY,

admin_id BIGINT NOT NULL
REFERENCES admin_users(id)
ON DELETE CASCADE,

token_hash CHAR(64) NOT NULL UNIQUE,

expires_at TIMESTAMPTZ NOT NULL,

created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

CONSTRAINT admin_sessions_token_hash_length
CHECK (length(token_hash) = 64)
);

CREATE INDEX IF NOT EXISTS idx_admin_sessions_admin_id
ON admin_sessions (admin_id);

CREATE INDEX IF NOT EXISTS idx_admin_sessions_expires_at
ON admin_sessions (expires_at);

CREATE INDEX IF NOT EXISTS idx_admin_users_email
ON admin_users (email);

