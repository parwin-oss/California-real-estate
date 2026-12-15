ALTER TABLE listings
    DROP CONSTRAINT listings_status_check,
    DROP CONSTRAINT listings_category_check;

UPDATE listings
SET status = 'hidden'
WHERE status IN ('draft', 'inactive', 'withdrawn');

UPDATE listings
SET category = 'single-family'
WHERE lower(category) IN ('houses', 'house', 'single family');

ALTER TABLE listings
    ADD CONSTRAINT listings_status_check
        CHECK (status IN ('active', 'pending', 'sold', 'hidden')),
    ADD CONSTRAINT listings_category_check
        CHECK (category IN ('multi-family', 'single-family', 'condos', 'land'));
