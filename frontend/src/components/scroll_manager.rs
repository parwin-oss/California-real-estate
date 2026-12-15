use leptos::prelude::*;

#[cfg(feature = "hydrate")]
fn schedule_scroll_step(
    window: web_sys::Window,
    document: web_sys::Document,
    id: String,
    start: f64,
) {
    use wasm_bindgen::{closure::Closure, JsCast};

    let callback_window = window.clone();
    let callback_document = document.clone();
    let callback_id = id.clone();
    let callback = Closure::<dyn FnMut(f64)>::wrap(Box::new(move |_timestamp| {
        let now = callback_window
            .performance()
            .map(|performance| performance.now())
            .unwrap_or(start);
        if let Some(element) = callback_document.get_element_by_id(&callback_id) {
            element.scroll_into_view();
            return;
        }
        if now - start < 600.0 {
            schedule_scroll_step(
                callback_window.clone(),
                callback_document.clone(),
                callback_id.clone(),
                start,
            );
        }
    }));

    let _ = window.request_animation_frame(callback.as_ref().unchecked_ref());
    callback.forget();
}

#[cfg(feature = "hydrate")]
fn schedule_scroll(hash: String) {
    let Some(window) = web_sys::window() else {
        return;
    };
    if hash.is_empty() {
        window.scroll_to_with_x_and_y(0.0, 0.0);
        return;
    }
    let Some(document) = window.document() else {
        return;
    };
    let start = window
        .performance()
        .map(|performance| performance.now())
        .unwrap_or(0.0);
    schedule_scroll_step(
        window,
        document,
        hash.trim_start_matches('#').to_owned(),
        start,
    );
}

#[component]
pub fn ScrollManager() -> impl IntoView {
    #[cfg(feature = "hydrate")]
    {
        use leptos_router::hooks::use_location;
        let location = use_location();
        Effect::new(move |_| {
            let _pathname = location.pathname.get();
            let hash = location.hash.get();
            schedule_scroll(hash);
        });
    }

    ().into_any()
}
