ALTER TABLE listings
    ADD COLUMN latitude DOUBLE PRECISION,
    ADD COLUMN longitude DOUBLE PRECISION,
    ADD COLUMN source_url TEXT;

ALTER TABLE listings
    ADD CONSTRAINT listings_coordinates_pair
    CHECK ((latitude IS NULL) = (longitude IS NULL));
