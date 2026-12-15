use leptos::prelude::*;

#[component]
pub fn Pagination(current_page: i64, total_pages: i64, base_url: String) -> impl IntoView {
    let previous_page = current_page - 1;
    let next_page = current_page + 1;

    let separator = if base_url.ends_with('?') {
        ""
    } else if base_url.contains('?') {
        "&"
    } else {
        "?"
    };
    let previous_url = format!("{base_url}{separator}page={previous_page}");
    let next_url = format!("{base_url}{separator}page={next_page}");

    if total_pages <= 1 {
        return ().into_any();
    }

    view! {
    <nav class="pagination" aria-label="Pagination">
    {if current_page > 1 {
    view! {
    <a
    class="pagination-link"
    href=previous_url
    rel="prev"
    >
    "Previous"
    </a>
    }.into_any()
    } else {
    view! { <span class="pagination-disabled">"Previous"</span> }.into_any()
    }}

    <span class="pagination-current">
    {format!("Page {current_page} of {total_pages}")}
    </span>

    {if current_page < total_pages {
    view! {
    <a
    class="pagination-link"
    href=next_url
    rel="next"
    >
    "Next"
    </a>
    }.into_any()
    } else {
    view! { <span class="pagination-disabled">"Next"</span> }.into_any()
    }}
    </nav>
    }
    .into_any()
}
