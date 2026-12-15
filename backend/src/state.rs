use std::{path::PathBuf, sync::Arc};

use axum::extract::FromRef;
use leptos::config::LeptosOptions;
use shared::ports::{AdminListingRepo, LeadRepo, ListingRepo, TestimonialRepo};
use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,

    pub listing_repo: Arc<dyn ListingRepo>,
    pub lead_repo: Arc<dyn LeadRepo>,
    pub admin_listing_repo: Arc<dyn AdminListingRepo>,
    pub testimonial_repo: Arc<dyn TestimonialRepo>,

    pub cookie_secure: bool,
    pub allowed_origins: Arc<Vec<String>>,
    pub public_base_url: Arc<String>,
    pub trust_proxy_headers: bool,
    pub upload_dir: Arc<PathBuf>,

    pub leptos_options: LeptosOptions,
}

impl AppState {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        db: PgPool,
        listing_repo: Arc<dyn ListingRepo>,
        lead_repo: Arc<dyn LeadRepo>,
        admin_listing_repo: Arc<dyn AdminListingRepo>,
        testimonial_repo: Arc<dyn TestimonialRepo>,
        cookie_secure: bool,
        allowed_origins: Vec<String>,
        public_base_url: String,
        trust_proxy_headers: bool,
        upload_dir: PathBuf,
        leptos_options: LeptosOptions,
    ) -> Self {
        Self {
            db,
            listing_repo,
            lead_repo,
            admin_listing_repo,
            testimonial_repo,
            cookie_secure,
            allowed_origins: Arc::new(allowed_origins),
            public_base_url: Arc::new(public_base_url),
            trust_proxy_headers,
            upload_dir: Arc::new(upload_dir),
            leptos_options,
        }
    }
}

impl FromRef<AppState> for LeptosOptions {
    fn from_ref(state: &AppState) -> Self {
        state.leptos_options.clone()
    }
}
