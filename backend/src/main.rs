use std::net::SocketAddr;
use std::{error::Error, fs, path::PathBuf, sync::Arc};

use axum::{
    body::Body,
    extract::State,
    http::{header, HeaderValue, Request, StatusCode},
    middleware::{from_fn, from_fn_with_state, Next},
    routing::{get, post},
    Json, Router,
};
use leptos::prelude::*;
use leptos_axum::LeptosRoutes;
use serde_json::{json, Value};
use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;
use tower_http::{compression::CompressionLayer, services::ServeDir};
use tracing_subscriber::EnvFilter;

use backend::{
    admin_repos::PgAdminListingRepo,
    api, auth,
    auth::bootstrap::bootstrap_admin,
    config::Config,
    db, email,
    rapidapi::RapidApiListings,
    repos::{PgLeadRepo, PgListingRepo},
    state::AppState,
    testimonial_repo::PgTestimonialRepo,
};
use frontend::{shell, App};
use shared::ports::{AdminListingRepo, LeadRepo, ListingRepo};

async fn health_check() -> Json<Value> {
    Json(json!({
    "status": "ok",
    "service": "najaf-ahmadi-homes"
    }))
}

async fn readiness_check(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
    let result: Result<i64, sqlx::Error> = sqlx::query_scalar(
        "SELECT COUNT(*) FROM lead_email_outbox WHERE status IN ('pending', 'sending')",
    )
    .fetch_one(&state.db)
    .await;

    match result {
        Ok(outbox_backlog) => (
            StatusCode::OK,
            Json(json!({
                "status": "ready",
                "database": "ok",
                "email_outbox_backlog": outbox_backlog,
            })),
        ),
        Err(error) => {
            tracing::error!("Readiness database check failed: {error}");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({
                    "status": "not_ready",
                    "database": "unavailable",
                    "email_outbox_backlog": null,
                })),
            )
        }
    }
}

async fn cache_headers(request: Request<Body>, next: Next) -> axum::response::Response {
    let path = request.uri().path().to_owned();
    let mut response = next.run(request).await;
    let is_hashed_asset = response.status().is_success()
        && (path.starts_with("/pkg/") || path.starts_with("/images/"));
    let is_upload = path.starts_with("/uploads/");
    let is_static_asset = response.status().is_success()
        && (path.starts_with("/brand/")
            || path.starts_with("/leaflet/")
            || path.starts_with("/guides/")
            || matches!(
                std::path::Path::new(&path)
                    .extension()
                    .and_then(|extension| extension.to_str()),
                Some(
                    "js" | "css"
                        | "svg"
                        | "png"
                        | "jpg"
                        | "jpeg"
                        | "webp"
                        | "ico"
                        | "pdf"
                        | "woff"
                        | "woff2"
                )
            ));

    let cache_policy = if path.starts_with("/api/") {
        Some("no-store")
    } else if is_hashed_asset {
        Some("public, max-age=31536000, immutable")
    } else if is_upload {
        Some("public, max-age=3600, stale-while-revalidate=86400")
    } else if is_static_asset {
        Some("public, max-age=86400, stale-while-revalidate=604800")
    } else if response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("text/html"))
    {
        Some("no-cache, max-age=0, must-revalidate")
    } else {
        Some("no-store")
    };

    if let Some(policy) = cache_policy {
        response.headers_mut().insert(
            header::CACHE_CONTROL,
            axum::http::HeaderValue::from_static(policy),
        );
    }
    response
}

async fn security_headers(request: Request<Body>, next: Next) -> axum::response::Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    headers.insert(
        header::X_FRAME_OPTIONS,
        HeaderValue::from_static("SAMEORIGIN"),
    );
    headers.insert(
        header::HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );
    headers.insert(
        header::HeaderName::from_static("cross-origin-opener-policy"),
        HeaderValue::from_static("same-origin"),
    );
    response
}

#[tokio::main]
async fn main() {
    if let Err(error) = run().await {
        eprintln!("Application startup or server execution failed: {error}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), Box<dyn Error + Send + Sync>> {
    match fs::metadata(".env") {
        Ok(_) => {
            dotenvy::dotenv()?;
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(Box::new(error)),
    }

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = Config::from_env()?;
    fs::create_dir_all(&config.upload_dir)?;

    let leptos_config = leptos::config::get_configuration(Some("Cargo.toml"))?;

    let leptos_options = leptos_config.leptos_options;
    let package_dir =
        PathBuf::from(leptos_options.site_root.as_ref()).join(leptos_options.site_pkg_dir.as_ref());

    tracing::info!("Connecting to PostgreSQL...");

    let pool = db::connect(
        &config.database_url,
        config.db_max_connections,
        config.db_acquire_timeout_seconds,
    )
    .await?;

    db::initialize(&pool, config.seed_demo).await?;

    bootstrap_admin(&pool).await?;

    if let Some(smtp_config) = config.smtp {
        tokio::spawn(email::run_worker(pool.clone(), smtp_config));
    } else {
        tracing::warn!(
            "SMTP not configured; inquiries will be saved but email delivery is disabled"
        );
    }

    let rapidapi = RapidApiListings::from_env()?;
    if rapidapi.is_none() {
        tracing::warn!(
            "RapidAPI listing integration is not configured; serving database listings only"
        );
    }
    let listing_repo: Arc<dyn ListingRepo> =
        Arc::new(PgListingRepo::new(pool.clone()).with_rapidapi(rapidapi));

    let lead_repo: Arc<dyn LeadRepo> = Arc::new(PgLeadRepo::new(pool.clone()));

    let admin_listing_repo: Arc<dyn AdminListingRepo> =
        Arc::new(PgAdminListingRepo::new(pool.clone()));
    let testimonial_repo = Arc::new(PgTestimonialRepo::new(pool.clone()));

    let state = AppState::new(
        pool,
        listing_repo,
        lead_repo,
        admin_listing_repo,
        testimonial_repo.clone(),
        config.cookie_secure,
        config.allowed_origins,
        config.public_base_url,
        config.trust_proxy_headers,
        config.upload_dir.clone(),
        leptos_options.clone(),
    );

    let leptos_routes = leptos_axum::generate_route_list(App);

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/health/ready", get(readiness_check))
        .route("/robots.txt", get(api::seo::robots))
        .route("/sitemap.xml", get(api::seo::sitemap))
        .nest_service("/pkg", ServeDir::new(package_dir))
        .nest_service("/uploads", ServeDir::new(config.upload_dir.clone()))
        .nest("/api/v1", api::router(state.clone()))
        .route(
            "/api/admin/upload",
            post(api::admin_images::upload_admin_image)
                .route_layer(from_fn_with_state(
                    state.clone(),
                    auth::middleware::require_admin,
                ))
                .layer(axum::extract::DefaultBodyLimit::max(16 * 1024 * 1024)),
        )
        .leptos_routes_with_context(
            &state,
            leptos_routes,
            {
                let state = state.clone();

                move || {
                    provide_context(state.clone());
                    provide_context(state.listing_repo.clone());
                    provide_context(state.lead_repo.clone());
                    provide_context(state.testimonial_repo.clone());
                    provide_context(shared::network::TrustProxyHeaders(
                        state.trust_proxy_headers,
                    ));
                }
            },
            {
                let options = leptos_options.clone();

                move || shell(options.clone())
            },
        )
        .fallback(leptos_axum::file_and_error_handler::<AppState, _>(shell))
        .layer(TraceLayer::new_for_http())
        .layer(CompressionLayer::new())
        .layer(from_fn(cache_headers))
        .layer(from_fn(security_headers))
        .with_state(state);

    let listener = TcpListener::bind(config.bind_addr).await?;

    tracing::info!(
        "Najaf Ahmadi Homes server listening on {}",
        config.bind_addr
    );

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;

    Ok(())
}
