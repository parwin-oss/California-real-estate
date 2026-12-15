use leptos::prelude::*;
use leptos_router::{
    components::{Route, Routes},
    path,
};

use crate::pages::{
    admin::AdminPage,
    home::HomePage,
    info::{AboutPage, BuyerServicesPage, ContactPage, SellerServicesPage},
    listing::ListingPage,
    listings::ListingsPage,
    mortgage_calculator::MortgageCalculatorPage,
    not_found::NotFoundPage,
};

#[component]
pub fn AppRoutes() -> impl IntoView {
    view! {
    <Routes fallback=NotFoundPage>
    <Route
    path=path!("/")
    view=HomePage
    />

    <Route
    path=path!("/admin")
    view=AdminPage
    />
    <Route
    path=path!("/admin/login")
    view=AdminPage
    />
    <Route
    path=path!("/admin/dashboard")
    view=AdminPage
    />

    <Route
    path=path!("/properties")
    view=ListingsPage
    />

    <Route
    path=path!("/properties/:id")
    view=ListingPage
    />
    <Route
    path=path!("/listing/:slug")
    view=ListingPage
    />
    <Route
    path=path!("/mortgage-calculator")
    view=MortgageCalculatorPage
    />
    <Route
    path=path!("/about")
    view=AboutPage
    />
    <Route
    path=path!("/contact")
    view=ContactPage
    />
    <Route
    path=path!("/buyers")
    view=BuyerServicesPage
    />
    <Route
    path=path!("/sellers")
    view=SellerServicesPage
    />
    <Route
    path=path!("/sell")
    view=SellerServicesPage
    />
    </Routes>
    }
}
