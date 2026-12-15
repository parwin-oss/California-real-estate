ALTER TABLE leads
    ADD COLUMN listing_id BIGINT REFERENCES listings(id) ON DELETE SET NULL,
    ADD COLUMN handled_at TIMESTAMPTZ;

CREATE INDEX idx_leads_listing_id ON leads (listing_id);
