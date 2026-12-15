use axum::{
    body::{to_bytes, Body},
    extract::ConnectInfo,
    http::{header, Method, Request, Response, StatusCode},
    Extension, Router,
};
use backend::{
    admin_repos::PgAdminListingRepo,
    api,
    auth::password::hash_password,
    db,
    repos::{PgLeadRepo, PgListingRepo},
    state::AppState,
    testimonial_repo::PgTestimonialRepo,
};
use rand::{rngs::OsRng, RngCore};
use serde_json::{json, Value};
use shared::ports::{AdminListingRepo, LeadRepo, ListingRepo};
use sqlx::postgres::PgPoolOptions;
use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::Arc,
};
use tower::ServiceExt;

async fn send(
    app: &Router,
    method: Method,
    uri: &str,
    cookie: Option<&str>,
    origin: Option<&str>,
    body: Option<Value>,
) -> Response<Body> {
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    if let Some(origin) = origin {
        request = request.header(header::ORIGIN, origin);
    }
    if body.is_some() {
        request = request.header(header::CONTENT_TYPE, "application/json");
    }

    app.clone()
        .oneshot(
            request
                .body(Body::from(
                    body.map_or_else(String::new, |value| value.to_string()),
                ))
                .expect("build HTTP smoke-test request"),
        )
        .await
        .expect("send HTTP smoke-test request")
}

async fn response_json(response: Response<Body>) -> Value {
    serde_json::from_slice(
        &to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("read HTTP response body"),
    )
    .expect("decode HTTP response JSON")
}

#[tokio::test]
async fn admin_auth_property_crud_and_contact_http_smoke_flow() {
    let Ok(database_url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Skipping database smoke test: TEST_DATABASE_URL is not set");
        return;
    };

    let pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&database_url)
        .await
        .expect("connect to TEST_DATABASE_URL");
    let database_name: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(&pool)
        .await
        .expect("read test database name");
    assert!(
        database_name.to_ascii_lowercase().contains("test"),
        "refusing to run destructive smoke tests against database `{database_name}`; use an isolated database whose name contains `test`"
    );
    db::initialize(&pool, false)
        .await
        .expect("apply migrations to isolated test database");

    let mut random = [0_u8; 8];
    OsRng.fill_bytes(&mut random);
    let unique = u64::from_ne_bytes(random);
    let admin_email = format!("smoke-admin-{unique}@example.test");
    let lead_email = format!("smoke-lead-{unique}@example.test");
    let password = "SmokeTestPassword!2026";
    let password_hash = hash_password(password).expect("hash smoke-test password");
    sqlx::query("INSERT INTO admin_users (email, password_hash) VALUES ($1, $2)")
        .bind(&admin_email)
        .bind(&password_hash)
        .execute(&pool)
        .await
        .expect("insert temporary smoke-test administrator");
    let duplicate_admin_email = format!("smoke-duplicate-{unique}@example.test");
    sqlx::query("INSERT INTO admin_users (email, password_hash) VALUES ($1, $2)")
        .bind(&duplicate_admin_email)
        .bind(&password_hash)
        .execute(&pool)
        .await
        .expect("insert duplicate-email smoke-test administrator");

    let listing_repo: Arc<dyn ListingRepo> = Arc::new(PgListingRepo::new(pool.clone()));
    let lead_repo: Arc<dyn LeadRepo> = Arc::new(PgLeadRepo::new(pool.clone()));
    let admin_listing_repo: Arc<dyn AdminListingRepo> =
        Arc::new(PgAdminListingRepo::new(pool.clone()));
    let testimonial_repo = Arc::new(PgTestimonialRepo::new(pool.clone()));
    let leptos_options = leptos::config::get_configuration(Some("Cargo.toml"))
        .expect("load Leptos config")
        .leptos_options;
    let state = AppState::new(
        pool.clone(),
        listing_repo,
        lead_repo,
        admin_listing_repo,
        testimonial_repo,
        false,
        vec!["http://localhost".to_owned()],
        "http://localhost".to_owned(),
        false,
        std::path::PathBuf::from("uploads"),
        leptos_options,
    );
    let remote = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 3000);
    let app = Router::new()
        .nest("/api/v1", api::router(state.clone()))
        .with_state(state)
        .layer(Extension(ConnectInfo(remote)));

    let unauthorized = send(
        &app,
        Method::POST,
        "/api/v1/admin/listings",
        None,
        None,
        Some(json!({"title": "Unauthorized", "city": "Sacramento"})),
    )
    .await;
    assert_eq!(unauthorized.status(), StatusCode::UNAUTHORIZED);

    let unauthorized_account =
        send(&app, Method::GET, "/api/v1/admin/account", None, None, None).await;
    assert_eq!(unauthorized_account.status(), StatusCode::UNAUTHORIZED);

    let unauthorized_update = send(
        &app,
        Method::PUT,
        "/api/v1/admin/listings/1",
        None,
        None,
        Some(json!({"title": "Unauthorized", "city": "Sacramento"})),
    )
    .await;
    assert_eq!(unauthorized_update.status(), StatusCode::UNAUTHORIZED);

    let unauthorized_delete = send(
        &app,
        Method::DELETE,
        "/api/v1/admin/listings/1",
        None,
        None,
        None,
    )
    .await;
    assert_eq!(unauthorized_delete.status(), StatusCode::UNAUTHORIZED);

    let login = send(
        &app,
        Method::POST,
        "/api/v1/auth/login",
        None,
        Some("http://localhost"),
        Some(json!({"email": admin_email, "password": password})),
    )
    .await;
    assert_eq!(login.status(), StatusCode::OK);
    let cookie = login
        .headers()
        .get(header::SET_COOKIE)
        .expect("login response should set session cookie")
        .to_str()
        .expect("session cookie should be valid header text")
        .split(';')
        .next()
        .expect("session cookie pair")
        .to_owned();

    let session = send(
        &app,
        Method::GET,
        "/api/v1/auth/session",
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(session.status(), StatusCode::OK);
    assert_eq!(response_json(session).await["authenticated"], true);

    let create = send(
        &app,
        Method::POST,
        "/api/v1/admin/listings",
        Some(&cookie),
        Some("http://localhost"),
        Some(json!({
            "title": format!("Smoke Test Home {unique}"),
            "city": "Sacramento"
        })),
    )
    .await;
    assert_eq!(create.status(), StatusCode::CREATED);
    let created = response_json(create).await;
    let listing_id = created["id"].as_i64().expect("created property id");
    let created_slug = created["slug"]
        .as_str()
        .expect("created property slug")
        .to_owned();
    assert_eq!(created["price"], 0);
    assert_eq!(created["category"], "single-family");
    assert_eq!(created["status"], "active");

    let admin_list = send(
        &app,
        Method::GET,
        "/api/v1/admin/listings?page=1&per_page=100",
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(admin_list.status(), StatusCode::OK);
    assert!(response_json(admin_list).await["items"]
        .as_array()
        .unwrap()
        .iter()
        .any(|listing| listing["id"] == listing_id));

    let duplicate = send(
        &app,
        Method::POST,
        "/api/v1/admin/listings",
        Some(&cookie),
        Some("http://localhost"),
        Some(json!({
            "title": format!("Smoke Test Home {unique}"),
            "city": "Roseville"
        })),
    )
    .await;
    assert_eq!(duplicate.status(), StatusCode::CREATED);
    let duplicate = response_json(duplicate).await;
    let duplicate_id = duplicate["id"].as_i64().expect("duplicate property id");
    assert_ne!(created_slug, duplicate["slug"].as_str().unwrap());

    let update = send(
        &app,
        Method::PUT,
        &format!("/api/v1/admin/listings/{listing_id}"),
        Some(&cookie),
        Some("http://localhost"),
        Some(json!({
            "title": format!("Updated Smoke Home {unique}"),
            "description": "Updated property description",
            "address": "123 Test Avenue",
            "city": "Roseville",
            "postal_code": "95678",
            "category": "single-family",
            "price": 825000,
            "bedrooms": 4,
            "bathrooms": 2.5,
            "sqft": 2400,
            "features": "Updated features",
            "is_featured": true
        })),
    )
    .await;
    assert_eq!(update.status(), StatusCode::OK);
    let updated = response_json(update).await;
    assert_eq!(updated["city"], "Roseville");
    assert_eq!(updated["address"], "123 Test Avenue");
    assert_eq!(updated["postal_code"], "95678");
    assert_eq!(updated["category"], "single-family");
    assert_eq!(updated["price"], 825000);
    assert_eq!(updated["bedrooms"], 4);
    assert_eq!(updated["bathrooms"], 2.5);
    assert_eq!(updated["sqft"], 2400);
    assert_eq!(updated["is_featured"], true);

    let hide = send(
        &app,
        Method::PUT,
        &format!("/api/v1/admin/listings/{listing_id}"),
        Some(&cookie),
        Some("http://localhost"),
        Some(json!({
            "title": format!("Updated Smoke Home {unique}"),
            "description": "Updated property description",
            "address": "123 Test Avenue",
            "city": "Roseville",
            "postal_code": "95678",
            "category": "single-family",
            "price": 825000,
            "bedrooms": 4,
            "bathrooms": 2.5,
            "sqft": 2400,
            "features": "Updated features",
            "is_featured": true,
            "status": "hidden"
        })),
    )
    .await;
    assert_eq!(hide.status(), StatusCode::OK);
    assert_eq!(response_json(hide).await["status"], "hidden");

    let public_search = send(
        &app,
        Method::GET,
        "/api/v1/listings?category=single-family&status=all&per_page=48",
        None,
        None,
        None,
    )
    .await;
    assert_eq!(public_search.status(), StatusCode::OK);
    let public_search = response_json(public_search).await;
    let public_ids = public_search["items"].as_array().unwrap();
    assert!(!public_ids.iter().any(|listing| listing["id"] == listing_id));
    assert!(public_ids
        .iter()
        .any(|listing| listing["id"] == duplicate_id));

    let inquiry = send(
        &app,
        Method::POST,
        "/api/v1/leads",
        None,
        None,
        Some(json!({
            "name": "Smoke Test Buyer",
            "email": lead_email,
            "phone": "(916) 555-0100",
            "message": "I would like to discuss a property.",
            "intent": "buy"
        })),
    )
    .await;
    assert_eq!(inquiry.status(), StatusCode::CREATED);

    for id in [listing_id, duplicate_id] {
        let delete = send(
            &app,
            Method::DELETE,
            &format!("/api/v1/admin/listings/{id}"),
            Some(&cookie),
            Some("http://localhost"),
            None,
        )
        .await;
        assert_eq!(delete.status(), StatusCode::NO_CONTENT);
        let still_exists: bool =
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM listings WHERE id = $1)")
                .bind(id)
                .fetch_one(&pool)
                .await
                .expect("verify deleted property is absent");
        assert!(!still_exists);
    }

    let new_admin_email = format!("smoke-admin-updated-{unique}@example.test");
    let new_password = "UpdatedSmokePassword!2026";

    let wrong_password = send(
        &app,
        Method::PUT,
        "/api/v1/admin/account/email",
        Some(&cookie),
        Some("http://localhost"),
        Some(json!({
            "new_email": new_admin_email,
            "current_password": "IncorrectPassword!2026"
        })),
    )
    .await;
    assert_eq!(wrong_password.status(), StatusCode::UNAUTHORIZED);

    let change_email = send(
        &app,
        Method::PUT,
        "/api/v1/admin/account/email",
        Some(&cookie),
        Some("http://localhost"),
        Some(json!({
            "new_email": new_admin_email,
            "current_password": password
        })),
    )
    .await;
    assert_eq!(change_email.status(), StatusCode::OK);

    let duplicate_email = send(
        &app,
        Method::PUT,
        "/api/v1/admin/account/email",
        Some(&cookie),
        Some("http://localhost"),
        Some(json!({
            "new_email": duplicate_admin_email,
            "current_password": password
        })),
    )
    .await;
    assert_eq!(duplicate_email.status(), StatusCode::CONFLICT);

    let change_password = send(
        &app,
        Method::PUT,
        "/api/v1/admin/account/password",
        Some(&cookie),
        Some("http://localhost"),
        Some(json!({
            "current_password": password,
            "new_password": new_password,
            "confirm_password": new_password
        })),
    )
    .await;
    assert_eq!(change_password.status(), StatusCode::OK);

    let updated_login = send(
        &app,
        Method::POST,
        "/api/v1/auth/login",
        None,
        Some("http://localhost"),
        Some(json!({"email": new_admin_email, "password": new_password})),
    )
    .await;
    assert_eq!(updated_login.status(), StatusCode::OK);

    sqlx::query("DELETE FROM leads WHERE email = $1")
        .bind(&lead_email)
        .execute(&pool)
        .await
        .expect("remove smoke-test inquiry");
    sqlx::query("DELETE FROM admin_users WHERE email = ANY($1)")
        .bind(&[new_admin_email.as_str(), duplicate_admin_email.as_str()][..])
        .execute(&pool)
        .await
        .expect("remove smoke-test administrator accounts");
}
