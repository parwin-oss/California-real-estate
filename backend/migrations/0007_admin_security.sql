ALTER TABLE admin_users
    ADD COLUMN failed_attempts INTEGER NOT NULL DEFAULT 0
        CHECK (failed_attempts >= 0),
    ADD COLUMN locked_until TIMESTAMPTZ,
    ADD COLUMN last_login_at TIMESTAMPTZ;

ALTER TABLE admin_sessions
    ADD COLUMN last_activity_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    ADD COLUMN ip TEXT,
    ADD COLUMN user_agent VARCHAR(512);

CREATE INDEX idx_admin_sessions_last_activity
    ON admin_sessions (last_activity_at DESC);

CREATE TABLE admin_audit_log (
    id BIGSERIAL PRIMARY KEY,
    admin_id BIGINT REFERENCES admin_users(id) ON DELETE SET NULL,
    action VARCHAR(64) NOT NULL,
    target TEXT,
    ip TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_admin_audit_log_admin_created
    ON admin_audit_log (admin_id, created_at DESC);

CREATE INDEX idx_admin_audit_log_created
    ON admin_audit_log (created_at DESC);
