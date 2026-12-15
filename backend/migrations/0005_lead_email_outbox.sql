CREATE TABLE lead_email_outbox (
    id BIGSERIAL PRIMARY KEY,
    lead_id BIGINT NOT NULL UNIQUE
        REFERENCES leads(id) ON DELETE CASCADE,
    status VARCHAR(16) NOT NULL DEFAULT 'pending'
        CHECK (status IN ('pending', 'sending', 'sent')),
    attempts INTEGER NOT NULL DEFAULT 0
        CHECK (attempts >= 0),
    available_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    locked_at TIMESTAMPTZ,
    sent_at TIMESTAMPTZ,
    last_error TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_lead_email_outbox_pending
    ON lead_email_outbox (available_at, id)
    WHERE status = 'pending';

CREATE INDEX idx_lead_email_outbox_stale
    ON lead_email_outbox (locked_at, id)
    WHERE status = 'sending';
