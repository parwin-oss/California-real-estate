use leptos::prelude::*;

#[component]
pub fn CategoryCard(
    title: String,
    description: String,
    href: String,
    variant: String,
    count: Option<i64>,
) -> impl IntoView {
    view! {
        <a class=format!("category-card {variant}") href=href>
            <div class="category-card-content">
                <h3>{title}</h3>
                <p>{description}</p>

                {count.map(|value| {
                    view! {
                        <span class="category-count">
                            {format!("{value} properties")}
                        </span>
                    }
                })}

                <span class="category-link">"Explore →"</span>
            </div>
        </a>
    }
}
