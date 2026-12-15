use sqlx::{postgres::PgPoolOptions, PgPool};
use tracing::{info, warn};

pub async fn connect(
    database_url: &str,
    max_connections: u32,
    acquire_timeout_seconds: u64,
) -> Result<PgPool, sqlx::Error> {
    let mut retry_delay = std::time::Duration::from_secs(1);
    for attempt in 1..=6 {
        let result = PgPoolOptions::new()
            .max_connections(max_connections)
            .min_connections(1)
            .acquire_timeout(std::time::Duration::from_secs(acquire_timeout_seconds))
            .connect(database_url)
            .await;

        match result {
            Ok(pool) => return Ok(pool),
            Err(error) if attempt == 6 => return Err(error),
            Err(_) => {
                warn!(
                    attempt,
                    retry_after_seconds = retry_delay.as_secs(),
                    "PostgreSQL connection failed; retrying"
                );
                tokio::time::sleep(retry_delay).await;
                retry_delay *= 2;
            }
        }
    }

    unreachable!("connection retry loop returns on every iteration")
}

pub async fn initialize(
    pool: &PgPool,
    seed_demo: bool,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    sqlx::migrate!("./migrations").run(pool).await?;

    info!("Database migrations completed");

    if seed_demo {
        seed_demo_listings(pool).await?;
    }

    Ok(())
}

async fn seed_demo_listings(pool: &PgPool) -> Result<(), sqlx::Error> {
    let listings = [
        (
            "DEMO-CA-001",
            "sample-roseville-contemporary",
            "Illustrative Sample · Roseville Contemporary",
            "Illustrative sample listing only. This is not a real property, is not currently offered for sale, and has no verified property-specific details. Photography is representative.",
            "100 Example Court",
            "Roseville",
            "CA",
            "95678",
            "single-family",
            1_275_000_i64,
            4_i32,
            3.5_f32,
            3_250_i32,
        ),
        (
            "DEMO-CA-002",
            "sample-folsom-modern-retreat",
            "Illustrative Sample · Folsom Modern Retreat",
            "Illustrative sample listing only. This is not a real property, is not currently offered for sale, and has no verified property-specific details. Photography is representative.",
            "200 Example Lane",
            "Folsom",
            "CA",
            "95630",
            "single-family",
            1_495_000_i64,
            4_i32,
            4.0_f32,
            3_800_i32,
        ),
        (
            "DEMO-CA-003",
            "sample-el-dorado-hills-estate",
            "Illustrative Sample · El Dorado Hills Estate",
            "Illustrative sample listing only. This is not a real property, is not currently offered for sale, and has no verified property-specific details. Photography is representative.",
            "300 Example Drive",
            "El Dorado Hills",
            "CA",
            "95762",
            "single-family",
            1_895_000_i64,
            5_i32,
            4.5_f32,
            4_600_i32,
        ),
        (
            "DEMO-CA-004",
            "sample-sacramento-modern-home",
            "Illustrative Sample · Sacramento Modern Home",
            "Illustrative sample listing only. This is not a real property, is not currently offered for sale, and has no verified property-specific details. Photography is representative.",
            "400 Example Avenue",
            "Sacramento",
            "CA",
            "95814",
            "single-family",
            1_050_000_i64,
            3_i32,
            3.0_f32,
            2_850_i32,
        ),
    ];
    let photo_ids = [
        "photo-1600210492486-724fe5c67fb0",
        "photo-1600607687939-ce8a6c25118c",
        "photo-1600566753086-00f18fb6b3ea",
        "photo-1600607687920-4e2a09cf159d",
    ];

    for (listing_index, listing) in listings.iter().copied().enumerate() {
        let cover_image_url = format!(
            "https://images.unsplash.com/{}?auto=format&fit=crop&w=1400&q=85&sample={}",
            photo_ids[listing_index], listing.0
        );
        let listing_id: i64 = sqlx::query_scalar(
            r#"
INSERT INTO listings (
mls_number,
slug,
title,
description,
address,
city,
state,
postal_code,
category,
price,
bedrooms,
bathrooms,
sqft,
cover_image_url,
features,
status,
is_featured,
is_demo
)
VALUES (
$1, $2, $3, $4, $5, $6, $7, $8,
$9, $10, $11, $12, $13,
$14, 'Illustrative sample details only; not verified property features.', 'active', TRUE, TRUE
)
ON CONFLICT (mls_number) DO UPDATE SET
slug = EXCLUDED.slug,
title = EXCLUDED.title,
description = EXCLUDED.description,
address = EXCLUDED.address,
city = EXCLUDED.city,
state = EXCLUDED.state,
postal_code = EXCLUDED.postal_code,
category = EXCLUDED.category,
price = EXCLUDED.price,
bedrooms = EXCLUDED.bedrooms,
bathrooms = EXCLUDED.bathrooms,
sqft = EXCLUDED.sqft,
cover_image_url = EXCLUDED.cover_image_url,
features = EXCLUDED.features,
is_featured = TRUE,
is_demo = TRUE,
status = 'active'
RETURNING id
"#,
        )
        .bind(listing.0)
        .bind(listing.1)
        .bind(listing.2)
        .bind(listing.3)
        .bind(listing.4)
        .bind(listing.5)
        .bind(listing.6)
        .bind(listing.7)
        .bind(listing.8)
        .bind(listing.9)
        .bind(listing.10)
        .bind(listing.11)
        .bind(listing.12)
        .bind(cover_image_url)
        .fetch_one(pool)
        .await?;

        for position in 0..photo_ids.len() {
            let photo_id = photo_ids[(listing_index + position) % photo_ids.len()];
            let image_path = format!(
                "https://images.unsplash.com/{photo_id}?auto=format&fit=crop&w=1400&q=85&sample={}-{}",
                listing.0, position
            );
            let thumbnail_path = format!(
                "https://images.unsplash.com/{photo_id}?auto=format&fit=crop&w=500&q=60&sample={}-{}",
                listing.0, position
            );
            let room = ["exterior", "living_room", "kitchen", "backyard"][position];
            let caption = format!(
                "Representative sample photo {}; not specific to this sample property.",
                position + 1
            );
            sqlx::query(
                r#"
INSERT INTO listing_images (
    listing_id, path, thumbnail_path, original_name, room, caption,
    content_type, width, height, position, is_cover
)
VALUES ($1, $2, $3, $4, $5, $6, 'image/jpeg', 1400, 1000, $7, $8)
ON CONFLICT (path) DO NOTHING
"#,
            )
            .bind(listing_id)
            .bind(image_path)
            .bind(thumbnail_path)
            .bind(format!("{}-sample-{}.jpg", listing.0, position + 1))
            .bind(room)
            .bind(caption)
            .bind(position as i32)
            .bind(position == 0)
            .execute(pool)
            .await?;
        }
    }

    info!("Demo listings initialized");

    Ok(())
}
