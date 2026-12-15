

CREATE TABLE IF NOT EXISTS listings (
id BIGSERIAL PRIMARY KEY,
mls_number VARCHAR(80) UNIQUE,
slug VARCHAR(180) NOT NULL UNIQUE,
title VARCHAR(200) NOT NULL,
description TEXT NOT NULL DEFAULT '',
address VARCHAR(300) NOT NULL,
city VARCHAR(120) NOT NULL,
state VARCHAR(80) NOT NULL DEFAULT 'CA',
postal_code VARCHAR(20) NOT NULL DEFAULT '',
category VARCHAR(30) NOT NULL
CHECK (category IN (
'multi-family',
'houses',
'condos',
'land'
)),
price BIGINT NOT NULL DEFAULT 0 CHECK (price >= 0),
bedrooms INTEGER NOT NULL DEFAULT 0 CHECK (bedrooms >= 0),
bathrooms REAL NOT NULL DEFAULT 0 CHECK (bathrooms >= 0),
sqft INTEGER NOT NULL DEFAULT 0 CHECK (sqft >= 0),
status VARCHAR(20) NOT NULL DEFAULT 'active'
CHECK (status IN (
'active',
'pending',
'sold',
'withdrawn'
)),
cover_image_url TEXT,
is_featured BOOLEAN NOT NULL DEFAULT FALSE,
is_demo BOOLEAN NOT NULL DEFAULT FALSE,
created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_listings_status
ON listings (status);

CREATE INDEX IF NOT EXISTS idx_listings_category
ON listings (category);

CREATE INDEX IF NOT EXISTS idx_listings_city
ON listings (city);

CREATE INDEX IF NOT EXISTS idx_listings_price
ON listings (price);

CREATE INDEX IF NOT EXISTS idx_listings_featured
ON listings (is_featured);

CREATE INDEX IF NOT EXISTS idx_listings_created_at
ON listings (created_at DESC);

CREATE TABLE IF NOT EXISTS leads (
id BIGSERIAL PRIMARY KEY,
name VARCHAR(150) NOT NULL,
email VARCHAR(254) NOT NULL,
phone VARCHAR(40),
message TEXT NOT NULL,
created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_leads_created_at
ON leads (created_at DESC);

CREATE INDEX IF NOT EXISTS idx_leads_email
ON leads (email);

