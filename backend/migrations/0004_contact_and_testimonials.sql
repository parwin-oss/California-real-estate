ALTER TABLE leads
    ADD COLUMN intent VARCHAR(10)
    CHECK (intent IS NULL OR intent IN ('buy', 'sell', 'invest', 'other'));

CREATE TABLE testimonials (
    id BIGSERIAL PRIMARY KEY,
    name VARCHAR(120) NOT NULL,
    city VARCHAR(120),
    text TEXT NOT NULL,
    rating INTEGER CHECK (rating IS NULL OR rating BETWEEN 1 AND 5),
    source VARCHAR(80),
    source_url TEXT,
    consent_given BOOLEAN NOT NULL DEFAULT FALSE,
    approved BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT testimonials_name_not_empty CHECK (length(trim(name)) > 0),
    CONSTRAINT testimonials_text_not_empty CHECK (length(trim(text)) > 0)
);

CREATE INDEX idx_testimonials_public
    ON testimonials (approved, consent_given, created_at DESC);
