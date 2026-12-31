use leptos::prelude::*;

use crate::{brand, server_fns::SendContact};

#[component]
pub fn ContactForm(
    #[prop(optional)] listing_id: Option<i64>,
    #[prop(optional)] capture: bool,
    #[prop(optional)] evaluation: bool,
    #[prop(optional)] selected_topic: Option<RwSignal<String>>,
) -> impl IntoView {
    let action = ServerAction::<SendContact>::new();
    let value = action.value();
    let (guides_requested, set_guides_requested) = signal(false);

    view! {
        <div class={if capture || evaluation { "contact-form lead-capture-form" } else { "contact-form" }}>
            <ActionForm action=action>
                {if evaluation {
                    view! {
                        <label class="lead-field">
                            <span>"Your property address"</span>
                            <input
                                type="text"
                                name="property_address"
                                placeholder="Street address, City, CA"
                                aria-label="Your property address"
                                maxlength="250"
                                required
                            />
                        </label>
                    }.into_any()
                } else {
                    view! { <input type="hidden" name="property_address" value=""/> }.into_any()
                }}
                <label class="lead-field">
                    <span>{if evaluation { "Your name" } else { "Name" }}</span>
                    <input
                        type="text"
                        name="name"
                        placeholder=if evaluation { "Full name" } else { "Your name" }
                        aria-label="Your name"
                        autocomplete="name"
                        maxlength="100"
                        required
                    />
                </label>
                <label class="lead-field">
                    <span>{if evaluation { "Email or phone" } else { "Email" }}</span>
                    <input
                        type=if evaluation { "text" } else { "email" }
                        name="email"
                        placeholder=if evaluation { "Where to send it (email or phone)" } else { "Email address" }
                        aria-label=if evaluation { "Email or phone" } else { "Email address" }
                        autocomplete=if evaluation { "off" } else { "email" }
                        maxlength="254"
                        required=move || !evaluation
                    />
                </label>
                {evaluation.then(|| view! {
                    <input type="hidden" name="phone" value=""/>
                    <input type="hidden" name="intent" value=""/>
                })}
                {(!evaluation).then(|| view! {
                    <label class="lead-field">
                        <span>{if capture { "Phone" } else { "Phone (optional)" }}</span>
                        <input
                            type="tel"
                            name="phone"
                            placeholder=if capture { "Phone number" } else { "Phone (optional)" }
                            aria-label=if capture { "Phone number" } else { "Phone number (optional)" }
                            autocomplete="tel"
                            maxlength="30"
                            required=capture
                        />
                    </label>
                })}
                {capture.then(|| view! {
                    <label class="contact-intent-label">"I'm interested in..."
                        <select
                            name="intent"
                            required
                            prop:value=move || selected_topic
                                .map(|topic| topic_intent(&topic.get()).to_owned())
                                .unwrap_or_default()
                            on:change=move |event| {
                                if let Some(topic) = selected_topic {
                                    topic.set(event_target_value(&event));
                                }
                            }
                        >
                            <option value="">"Choose an option"</option>
                            <option value="buy">"Buying"</option>
                            <option value="sell">"Selling"</option>
                            <option value="invest">"Investing"</option>
                            <option value="both">"Both buying & selling"</option>
                            <option value="browse">"Just browsing"</option>
                        </select>
                    </label>
                    <label class="guide-opt-in">
                        <input
                            type="checkbox"
                            name="send_guides"
                            value="true"
                            on:change=move |event| set_guides_requested.set(event_target_checked(&event))
                        />
                        <span>"Send Me Free Guides"</span>
                    </label>
                })}
                {(!capture && !evaluation).then(|| view! {
                    <label class="contact-intent-label">"I want to"
                        <select id="contact-intent" name="intent">
                            <option value="">"Select an option (optional)"</option>
                            <option value="buy">"Buy"</option>
                            <option value="sell">"Sell"</option>
                            <option value="invest">"Invest"</option>
                            <option value="other">"Other"</option>
                        </select>
                    </label>
                })}
                <input
                    class="honeypot"
                    type="text"
                    name="website"
                    tabindex="-1"
                    autocomplete="off"
                    aria-hidden="true"
                />
                {listing_id.map(|id| view! {
                    <input type="hidden" name="listing_id" value=id/>
                })}
                {listing_id.is_none().then(|| view! {
                    <input type="hidden" name="tour_type" value=""/>
                    <input type="hidden" name="tour_date" value=""/>
                    <input type="hidden" name="tour_time" value=""/>
                })}
                {listing_id.map(|_| view! {
                    <label class="contact-intent-label">"Choose your tour"
                        <select name="tour_type">
                            <option value="in_person">"In-Person Private Showing"</option>
                            <option value="video_chat">"Live Video / FaceTime Tour"</option>
                        </select>
                    </label>
                    <label class="contact-intent-label">"Preferred date"
                        <input type="date" name="tour_date"/>
                    </label>
                    <label class="contact-intent-label">"Preferred time"
                        <input type="time" name="tour_time"/>
                    </label>
                })}
                {if capture || evaluation {
                    let message = if evaluation {
                        "Requesting a free home evaluation and comparative market analysis."
                    } else {
                        "Requesting a free consultation and information about real estate services."
                    };
                    view! {
                        <input
                            type="hidden"
                            name="message"
                            value=move || {
                                let topic = selected_topic.map(|topic| topic.get()).unwrap_or_default();
                                if !evaluation && !topic.is_empty() && topic_intent(&topic) != topic {
                                    format!("Requesting a free consultation about {topic}.")
                                } else {
                                    message.to_owned()
                                }
                            }
                        />
                    }.into_any()
                } else {
                    view! {
                        <textarea
                            name="message"
                            rows="4"
                            placeholder="Tell us what you are looking for"
                            aria-label="Your message"
                            minlength="10"
                            maxlength="3000"
                            required
                        ></textarea>
                    }.into_any()
                }}
                {(capture || evaluation).then(|| view! {
                    <p class="lead-identity">
                        {format!("CalDRE# {} · {}", brand::AGENT_DRE, brand::BROKERAGE_NAME)}
                    </p>
                })}
                <label class="lead-consent">
                    <input type="checkbox" name="consent" value="true" required/>
                    <span>{brand::TCPA_NOTICE}</span>
                </label>

                <button
                    type="submit"
                    disabled=move || action.pending().get()
                    aria-busy=move || action.pending().get().to_string()
                >
                    {move || action.pending().get().then(|| view! {
                        <span class="form-submit-spinner" aria-hidden="true"></span>
                    })}
                    {move || if action.pending().get() {
                        "Sending..."
                    } else if evaluation {
                        "Get My Free Evaluation →"
                    } else if capture && guides_requested.get() {
                        "Send My Free Guides →"
                    } else if capture {
                        "Book a Free Consultation"
                    } else if listing_id.is_some() {
                        "Request a Private Tour →"
                    } else {
                        "Send Message"
                    }}
                </button>

                {move || match value.get() {
                    Some(Ok(())) => view! {
                        <p class="form-success" role="status" aria-live="polite">
                            {if capture {
                                "Thank you. Your consultation request has been received."
                            } else if evaluation {
                                "Thank you. Your evaluation request has been received. We will follow up using the contact details provided."
                            } else if listing_id.is_some() {
                                "Thank you. Your private tour request has been received. Najaf will follow up to confirm."
                            } else {
                                "Thank you. Your inquiry has been saved."
                            }}
                        </p>
                        {move || (capture && guides_requested.get()).then(|| view! {
                            <div class="guide-download-links" aria-label="Free real estate guides">
                                <a href="/guides/buyer-guide.pdf" target="_blank" rel="noopener noreferrer">"Buyer Guide (PDF)"</a>
                                <a href="/guides/seller-guide.pdf" target="_blank" rel="noopener noreferrer">"Seller Guide (PDF)"</a>
                            </div>
                        })}
                    }.into_any(),
                    Some(Err(error)) => view! {
                        <p class="form-error" role="alert">{error.to_string()}</p>
                    }.into_any(),
                    None => ().into_any(),
                }}
            </ActionForm>
        </div>
    }
}

fn topic_intent(topic: &str) -> &'static str {
    match topic {
        "First-Time Home Buyers"
        | "Luxury & Move-Up Homes"
        | "Relocation Assistance"
        | "New Construction"
        | "buy" => "buy",
        "Seller Representation" | "sell" => "sell",
        "Investment Properties" | "invest" => "invest",
        "both" => "both",
        "browse" => "browse",
        _ => "",
    }
}
