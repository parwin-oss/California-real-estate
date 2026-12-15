pub mod admin_account;
pub mod admin_dashboard;
pub mod admin_images;
pub mod admin_leads;
pub mod admin_listings;
pub mod admin_testimonials;
pub mod admin_videos;
pub mod calculators;
pub mod leads;
pub mod listings;
pub mod metadata;
pub mod seo;
pub mod testimonials;
mod upload_paths;

use axum::{
    middleware::from_fn_with_state,
    routing::{get, patch, post, put},
    Router,
};

use crate::{
    auth::{handlers, middleware::require_admin},
    state::AppState,
};

pub fn router(state: AppState) -> Router<AppState> {
    let admin_routes = Router::new()
        .route("/dashboard", get(admin_dashboard::get_dashboard_summary))
        .route("/account", get(admin_account::get_account))
        .route("/account/email", put(admin_account::change_email))
        .route("/account/password", put(admin_account::change_password))
        .route(
            "/listings",
            get(admin_listings::list_admin_listings).post(admin_listings::create_admin_listing),
        )
        .route(
            "/listings/{id}",
            put(admin_listings::update_admin_listing).delete(admin_listings::delete_admin_listing),
        )
        .route(
            "/listings/{id}/images",
            get(admin_images::list_listing_images)
                .post(admin_images::upload_listing_image)
                .layer(axum::extract::DefaultBodyLimit::max(
                    admin_images::MAX_IMAGE_BYTES,
                )),
        )
        .route(
            "/listings/{id}/images/reorder",
            put(admin_images::reorder_listing_images),
        )
        .route(
            "/listings/{id}/images/{image_id}",
            put(admin_images::update_listing_image).delete(admin_images::delete_listing_image),
        )
        .route(
            "/listings/{id}/images/{image_id}/cover",
            put(admin_images::set_cover_image),
        )
        .route(
            "/listings/{id}/videos",
            post(admin_videos::upload_listing_video).layer(axum::extract::DefaultBodyLimit::max(
                admin_videos::MAX_VIDEO_BYTES,
            )),
        )
        .route(
            "/listings/{id}/videos/{filename}",
            axum::routing::delete(admin_videos::delete_listing_video),
        )
        .route("/leads", get(admin_leads::list_admin_leads))
        .route("/leads.csv", get(admin_leads::export_leads_csv))
        .route("/leads/{id}/handled", patch(admin_leads::mark_lead_handled))
        .route("/leads/{id}/status", put(admin_leads::update_lead_status))
        .route("/email-outbox", get(admin_leads::list_email_outbox))
        .route(
            "/email-outbox/{id}/retry",
            post(admin_leads::retry_email_outbox),
        )
        .route(
            "/calculators/mortgage",
            get(calculators::get_calculator_admin).put(calculators::update_calculator_admin),
        )
        .route(
            "/testimonials",
            get(admin_testimonials::list_admin_testimonials)
                .post(admin_testimonials::create_admin_testimonial),
        )
        .route(
            "/testimonials/{id}",
            put(admin_testimonials::update_admin_testimonial)
                .delete(admin_testimonials::delete_admin_testimonial),
        )
        .layer(axum::extract::DefaultBodyLimit::max(16 * 1024 * 1024))
        .route_layer(from_fn_with_state(state.clone(), require_admin));

    Router::new()
        // Public listing routes
        .route("/listings", get(listings::search_listings))
        .route("/listings/{id}", get(listings::get_listing))
        // Public metadata routes
        .route("/metadata/categories", get(metadata::get_categories))
        .route("/metadata/cities", get(metadata::get_cities))
        .route("/testimonials", get(testimonials::list_public_testimonials))
        .route(
            "/calculators/mortgage",
            get(calculators::get_mortgage_calculator),
        )
        // Public contact form
        .route("/leads", post(leads::create_lead))
        // Admin authentication
        .route("/auth/login", post(handlers::login))
        .route("/auth/logout", post(handlers::logout))
        .route("/auth/session", get(handlers::current_session))
        // Protected admin routes
        .nest("/admin", admin_routes)
}
