use leptos::prelude::*;
use leptos_meta::provide_meta_context;
use leptos_router::components::Router;

use crate::{components::layout::Layout, routes::AppRoutes};

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Router>
            <Layout>
                <AppRoutes />
            </Layout>
        </Router>
    }
}
