ALTER TABLE listings
    DROP CONSTRAINT listings_status_check,
    ADD CONSTRAINT listings_status_check
        CHECK (status IN ('active', 'pending', 'sold', 'withdrawn', 'draft', 'inactive'));

ALTER TABLE listings
    ADD COLUMN lot_size_sqft BIGINT CHECK (lot_size_sqft IS NULL OR lot_size_sqft >= 0),
    ADD COLUMN year_built INTEGER CHECK (year_built IS NULL OR year_built BETWEEN 1700 AND 2200),
    ADD COLUMN features TEXT NOT NULL DEFAULT '';

ALTER TABLE leads
    ADD COLUMN inquiry_status VARCHAR(20) NOT NULL DEFAULT 'new'
        CHECK (inquiry_status IN ('new', 'contacted', 'in_progress', 'closed'));

UPDATE leads
SET inquiry_status = 'contacted'
WHERE handled_at IS NOT NULL;

CREATE INDEX idx_leads_inquiry_status_created_at
    ON leads (inquiry_status, created_at DESC);

CREATE TABLE listing_images (
    id BIGSERIAL PRIMARY KEY,
    listing_id BIGINT NOT NULL REFERENCES listings(id) ON DELETE CASCADE,
    path TEXT NOT NULL,
    thumbnail_path TEXT NOT NULL,
    original_name VARCHAR(255) NOT NULL DEFAULT '',
    room VARCHAR(24) NOT NULL DEFAULT 'other'
        CHECK (room IN ('exterior', 'living_room', 'kitchen', 'dining', 'bedroom', 'bathroom', 'backyard', 'pool', 'garage', 'view', 'floor_plan', 'other')),
    caption VARCHAR(500) NOT NULL DEFAULT '',
    content_type VARCHAR(32) NOT NULL
        CHECK (content_type IN ('image/jpeg', 'image/png', 'image/webp')),
    width INTEGER NOT NULL CHECK (width > 0),
    height INTEGER NOT NULL CHECK (height > 0),
    position INTEGER NOT NULL DEFAULT 0 CHECK (position >= 0),
    is_cover BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT listing_images_path_unique UNIQUE (path)
);

CREATE INDEX idx_listing_images_listing_position
    ON listing_images (listing_id, position, id);

CREATE UNIQUE INDEX idx_listing_images_single_cover
    ON listing_images (listing_id)
    WHERE is_cover;
