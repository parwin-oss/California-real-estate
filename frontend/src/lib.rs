#![recursion_limit = "256"]

pub mod api;
pub mod app;
pub mod brand;
pub mod components;
pub mod pages;
pub mod routes;
pub mod server_fns;

pub mod shell;
pub use app::App;
pub use shell::shell;

#[cfg(feature = "hydrate")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "hydrate")]
#[wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(app::App);

    #[cfg(feature = "hydrate")]
    if let (Some(window), Ok(event)) = (web_sys::window(), web_sys::Event::new("leptos:hydrated")) {
        let _ = window.dispatch_event(&event);
    }
}
