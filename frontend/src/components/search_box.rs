use leptos::prelude::*;
use leptos_router::hooks::use_query_map;
use shared::Category;

use crate::server_fns::property_cities;

#[component]
pub fn SearchBox(#[prop(optional)] home: bool) -> impl IntoView {
    let cities = Resource::new(|| (), |_| property_cities());
    let query = use_query_map();
    let search_query = move || query.read().get("q").unwrap_or_default();
    let selected_category = move || {
        let value = query.read().get("category").unwrap_or_default();
        Category::parse(&value)
            .map(|category| category.as_str().to_owned())
            .unwrap_or(value)
    };
    let min_price = move || query.read().get("min_price").unwrap_or_default();
    let max_price = move || query.read().get("max_price").unwrap_or_default();
    let beds = move || query.read().get("beds").unwrap_or_default();
    let min_bath = move || query.read().get("min_bath").unwrap_or_default();

    view! {
        <div class=if home { "search-experience search-experience-home" } else { "search-experience" }>
            {home.then(|| view! {
                <nav class="search-mode-tabs" role="tablist" aria-label="Search options">
                    <button id="search-tab-property" type="button" role="tab" aria-selected="true" aria-controls="search-fields" data-search-mode="property">"Property Search"</button>
                    <button id="search-tab-alerts" type="button" role="tab" aria-selected="false" aria-controls="search-alerts" tabindex="-1" data-search-mode="alerts">"Alerts"</button>
                </nav>
            })}
            <form id="search-fields" class="property-search" role="tabpanel" aria-labelledby="search-tab-property" data-search-panel="property" action="/properties" method="get">
            <div class="search-field search-location-field">
                <label for="property-query">"Location"</label>
                <input
                    id="property-query"
                    type="search"
                    name="q"
                    placeholder="Enter City, Zip, County, Neighborhood"
                    maxlength="120"
                    prop:value=search_query
                />
            </div>
            <div class="search-field">
                <label for="property-location">"City"</label>
                <Suspense fallback=move || view! {
                    <select
                        id="property-location"
                        name="city"
                        prop:value=move || query.read().get("city").unwrap_or_default()
                    >
                        <option value="">"All cities"</option>
                    </select>
                }>
                    {move || match cities.get() {
                        Some(Ok(items)) => view! {
                            <select
                                id="property-location"
                                name="city"
                                prop:value=move || query.read().get("city").unwrap_or_default()
                            >
                                <option value="">"All cities"</option>
                                {items.into_iter().map(|item| view! {
                                    <option value=item.city.clone()>{item.city.clone()}</option>
                                }).collect_view()}
                            </select>
                        }.into_any(),
                        Some(Err(_)) => view! {
                            <select
                                id="property-location"
                                name="city"
                                prop:value=move || query.read().get("city").unwrap_or_default()
                            >
                                <option value="">"All cities"</option>
                                <option value="" disabled>"City filters unavailable"</option>
                            </select>
                        }.into_any(),
                        None => view! {
                            <select
                                id="property-location"
                                name="city"
                                prop:value=move || query.read().get("city").unwrap_or_default()
                            >
                                <option value="">"All cities"</option>
                            </select>
                        }.into_any(),
                    }}
                </Suspense>
            </div>

            {if home {
                view! {
                    <button class="search-button" type="submit">"Search"</button>
                    <button class="search-map-button" type="submit" name="view" value="map">"Map"</button>
                    <details class="search-more-filters">
                        <summary>"More filters"</summary>
                        <div class="search-more-fields">
                            <div class="search-field">
                                <label for="property-category">"Property type"</label>
                                <select id="property-category" name="category" prop:value=selected_category>
                                    <option value="">"Any type"</option>
                                    <option value="single-family">"Single Family"</option>
                                    <option value="multi-family">"Apartments"</option>
                                    <option value="condos">"Condos"</option>
                                    <option value="land">"Land"</option>
                                </select>
                            </div>
                            <div class="search-field">
                                <label for="property-min-price">"Minimum price"</label>
                                <input id="property-min-price" type="number" name="min_price" min="0" step="1000" placeholder="No minimum" prop:value=min_price/>
                            </div>
                            <div class="search-field">
                                <label for="property-max-price">"Maximum price"</label>
                                <input id="property-max-price" type="number" name="max_price" min="0" step="1000" placeholder="No maximum" prop:value=max_price/>
                            </div>
                            <div class="search-field">
                                <label for="property-beds">"Bedrooms"</label>
                                <select id="property-beds" name="beds" prop:value=beds>
                                    <option value="">"Any"</option>
                                    <option value="1">"1+"</option>
                                    <option value="2">"2+"</option>
                                    <option value="3">"3+"</option>
                                    <option value="4">"4+"</option>
                                    <option value="5">"5+"</option>
                                </select>
                            </div>
                            <div class="search-field">
                                <label for="property-baths">"Bathrooms"</label>
                                <select id="property-baths" name="min_bath" prop:value=min_bath>
                                    <option value="">"Any"</option>
                                    <option value="1">"1+"</option>
                                    <option value="2">"2+"</option>
                                    <option value="3">"3+"</option>
                                    <option value="4">"4+"</option>
                                </select>
                            </div>
                        </div>
                    </details>
                }.into_any()
            } else {
                view! {
                    <div class="search-field">
                        <label for="property-category">"Property type"</label>
                        <select id="property-category" name="category" prop:value=selected_category>
                            <option value="">"Any type"</option>
                            <option value="single-family">"Single Family"</option>
                            <option value="multi-family">"Apartments"</option>
                            <option value="condos">"Condos"</option>
                            <option value="land">"Land"</option>
                        </select>
                    </div>
                    <div class="search-field">
                        <label for="property-min-price">"Minimum price"</label>
                        <input id="property-min-price" type="number" name="min_price" min="0" step="1000" placeholder="No minimum" prop:value=min_price/>
                    </div>
                    <div class="search-field">
                        <label for="property-max-price">"Maximum price"</label>
                        <input id="property-max-price" type="number" name="max_price" min="0" step="1000" placeholder="No maximum" prop:value=max_price/>
                    </div>
                    <div class="search-field">
                        <label for="property-beds">"Bedrooms"</label>
                        <select id="property-beds" name="beds" prop:value=beds>
                            <option value="">"Any"</option>
                            <option value="1">"1+"</option>
                            <option value="2">"2+"</option>
                            <option value="3">"3+"</option>
                            <option value="4">"4+"</option>
                            <option value="5">"5+"</option>
                        </select>
                    </div>
                    <div class="search-field">
                        <label for="property-baths">"Bathrooms"</label>
                        <select id="property-baths" name="min_bath" prop:value=min_bath>
                            <option value="">"Any"</option>
                            <option value="1">"1+"</option>
                            <option value="2">"2+"</option>
                            <option value="3">"3+"</option>
                            <option value="4">"4+"</option>
                        </select>
                    </div>
                    <button class="search-button" type="submit">"Search Properties"</button>
                }.into_any()
            }}
            </form>
            {home.then(|| view! {
                <div class="search-mode-notes">
                    <section id="search-alerts" class="search-mode-note" role="tabpanel" aria-labelledby="search-tab-alerts" data-search-panel="alerts" hidden>
                        <h3>"Search Alerts"</h3>
                        <p>"Request a personal search update. No automatic alert subscription is created on this site."</p>
                        <a href="/contact">"Ask about a tailored search"</a>
                    </section>
                </div>
            })}
        </div>
    }
}
