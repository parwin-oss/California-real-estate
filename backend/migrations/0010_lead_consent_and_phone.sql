ALTER TABLE leads
    ALTER COLUMN email DROP NOT NULL,
    ADD COLUMN consent_given BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN consent_text TEXT NOT NULL DEFAULT '';

ALTER TABLE leads
    DROP CONSTRAINT IF EXISTS leads_intent_check;

ALTER TABLE leads
    ADD CONSTRAINT leads_intent_check
    CHECK (intent IS NULL OR intent IN ('buy', 'sell', 'invest', 'other', 'both', 'browse'));
