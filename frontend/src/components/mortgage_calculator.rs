use leptos::prelude::*;
use leptos_meta::{Link as CanonicalLink, Meta, Title};

use crate::brand;

#[derive(Debug, PartialEq)]
struct MortgageEstimate {
    loan_amount: f64,
    principal_and_interest: f64,
    property_tax: f64,
    insurance: f64,
    hoa: f64,
    pmi: f64,
    total_monthly: f64,
    total_interest: f64,
}

fn calculate_mortgage(
    price: f64,
    down_payment: f64,
    annual_rate: f64,
    term_years: f64,
    annual_property_tax: f64,
    annual_insurance: f64,
    monthly_hoa: f64,
) -> Result<MortgageEstimate, &'static str> {
    let values = [
        price,
        down_payment,
        annual_rate,
        term_years,
        annual_property_tax,
        annual_insurance,
        monthly_hoa,
    ];
    if values.iter().any(|value| !value.is_finite()) {
        return Err("Enter valid numbers in every field.");
    }
    if price <= 0.0 {
        return Err("Enter a home price greater than zero.");
    }
    if down_payment < 0.0 || down_payment > price {
        return Err("Down payment must be between zero and the home price.");
    }
    if !(0.0..=30.0).contains(&annual_rate) {
        return Err("Interest rate must be between 0% and 30%.");
    }
    if !(1.0..=40.0).contains(&term_years) {
        return Err("Loan term must be between 1 and 40 years.");
    }
    if annual_property_tax < 0.0 || annual_insurance < 0.0 || monthly_hoa < 0.0 {
        return Err("Taxes, insurance, and HOA fees cannot be negative.");
    }

    let loan_amount = price - down_payment;
    let months = term_years * 12.0;
    let monthly_rate = annual_rate / 1200.0;
    let principal_and_interest = if loan_amount == 0.0 {
        0.0
    } else if monthly_rate == 0.0 {
        loan_amount / months
    } else {
        loan_amount * monthly_rate / (1.0 - (1.0 + monthly_rate).powf(-months))
    };
    let property_tax = annual_property_tax / 12.0;
    let insurance = annual_insurance / 12.0;
    let down_payment_percent = down_payment / price * 100.0;
    let pmi = if down_payment_percent < 20.0 {
        loan_amount * 0.005 / 12.0
    } else {
        0.0
    };

    Ok(MortgageEstimate {
        loan_amount,
        principal_and_interest,
        property_tax,
        insurance,
        hoa: monthly_hoa,
        pmi,
        total_monthly: principal_and_interest + property_tax + insurance + monthly_hoa + pmi,
        total_interest: principal_and_interest * months - loan_amount,
    })
}

fn parse_number(value: &str) -> Option<f64> {
    value.trim().parse::<f64>().ok()
}

fn format_currency(value: f64) -> String {
    let rounded = format!("{:.0}", value.max(0.0).round());
    let mut grouped = String::with_capacity(rounded.len() + rounded.len() / 3);
    for (index, digit) in rounded.chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    format!("${}", grouped.chars().rev().collect::<String>())
}

#[component]
pub fn MortgageCalculator(initial_price: i64) -> impl IntoView {
    let price = initial_price.max(0).to_string();
    let initial_down_payment = (initial_price.max(0) as f64 * 0.2).round().to_string();
    let (price, set_price) = signal(price);
    let (down_payment, set_down_payment) = signal(initial_down_payment);
    let (down_payment_percent, set_down_payment_percent) = signal("20".to_owned());
    let (annual_rate, set_annual_rate) = signal("6.5".to_owned());
    let (term_years, set_term_years) = signal("30".to_owned());
    let (annual_property_tax, set_annual_property_tax) = signal("0".to_owned());
    let (annual_insurance, set_annual_insurance) = signal("0".to_owned());
    let (monthly_hoa, set_monthly_hoa) = signal("0".to_owned());

    let estimate = move || {
        let Some(price_value) = parse_number(&price.get()) else {
            return Err("Enter a valid home price.");
        };
        let Some(down_payment_value) = parse_number(&down_payment.get()) else {
            return Err("Enter a valid down payment.");
        };
        let Some(annual_rate_value) = parse_number(&annual_rate.get()) else {
            return Err("Enter a valid interest rate.");
        };
        let Some(term_years_value) = parse_number(&term_years.get()) else {
            return Err("Choose a valid loan term.");
        };
        let Some(annual_property_tax_value) = parse_number(&annual_property_tax.get()) else {
            return Err("Enter a valid annual property tax.");
        };
        let Some(annual_insurance_value) = parse_number(&annual_insurance.get()) else {
            return Err("Enter a valid annual insurance amount.");
        };
        let Some(monthly_hoa_value) = parse_number(&monthly_hoa.get()) else {
            return Err("Enter a valid monthly HOA fee.");
        };
        calculate_mortgage(
            price_value,
            down_payment_value,
            annual_rate_value,
            term_years_value,
            annual_property_tax_value,
            annual_insurance_value,
            monthly_hoa_value,
        )
    };

    view! {
        <section class="mortgage-calculator" aria-labelledby="mortgage-title">
            <div class="mortgage-heading">
                <div>
                    <p class="home-section-eyebrow">"PLAN WITH CLARITY"</p>
                    <h2 id="mortgage-title">"Payment estimate"</h2>
                </div>
            </div>
            <div class="mortgage-layout">
                <div class="mortgage-input-panel">
                    <fieldset class="mortgage-field-group">
                        <legend>"Home and down payment"</legend>
                        <div class="mortgage-field-grid">
                            <label class="mortgage-price-field" for="mortgage-price">"Home price (USD)"
                                <input
                                    id="mortgage-price"
                                    type="number"
                                    min="1"
                                    step="1000"
                                    prop:value=move || price.get()
                                    on:input=move |event| {
                                        let next = event_target_value(&event);
                                        set_price.set(next.clone());
                                        if let (Some(price), Some(down)) =
                                            (parse_number(&next), parse_number(&down_payment.get()))
                                        {
                                            set_down_payment_percent.set(
                                                if price > 0.0 {
                                                    format!("{:.2}", down / price * 100.0)
                                                } else {
                                                    "0".to_owned()
                                                },
                                            );
                                        }
                                    }
                                />
                            </label>
                            <label for="mortgage-down-payment">"Down payment (USD)"
                                <input
                                    id="mortgage-down-payment"
                                    type="number"
                                    min="0"
                                    step="1000"
                                    prop:value=move || down_payment.get()
                                    on:input=move |event| {
                                        let next = event_target_value(&event);
                                        set_down_payment.set(next.clone());
                                        if let (Some(price), Some(down)) =
                                            (parse_number(&price.get()), parse_number(&next))
                                        {
                                            set_down_payment_percent.set(
                                                if price > 0.0 {
                                                    format!("{:.2}", down / price * 100.0)
                                                } else {
                                                    "0".to_owned()
                                                },
                                            );
                                        }
                                    }
                                />
                            </label>
                            <label for="mortgage-down-percent">"Down payment (%)"
                                <input
                                    id="mortgage-down-percent"
                                    type="number"
                                    min="0"
                                    max="100"
                                    step="0.1"
                                    prop:value=move || down_payment_percent.get()
                                    on:input=move |event| {
                                        let next = event_target_value(&event);
                                        set_down_payment_percent.set(next.clone());
                                        if let (Some(price), Some(percent)) =
                                            (parse_number(&price.get()), parse_number(&next))
                                        {
                                            set_down_payment.set((price * percent / 100.0).to_string());
                                        }
                                    }
                                />
                            </label>
                        </div>
                    </fieldset>
                    <fieldset class="mortgage-field-group">
                        <legend>"Loan terms"</legend>
                        <div class="mortgage-field-grid">
                            <label for="mortgage-rate">"Annual interest rate (%)"
                                <input
                                    id="mortgage-rate"
                                    type="number"
                                    min="0"
                                    max="30"
                                    step="0.01"
                                    prop:value=move || annual_rate.get()
                                    on:input=move |event| set_annual_rate.set(event_target_value(&event))
                                />
                            </label>
                            <label for="mortgage-term">"Loan term"
                                <select
                                    id="mortgage-term"
                                    prop:value=move || term_years.get()
                                    on:change=move |event| set_term_years.set(event_target_value(&event))
                                >
                                    <option value="10">"10 years"</option>
                                    <option value="15">"15 years"</option>
                                    <option value="20">"20 years"</option>
                                    <option value="30">"30 years"</option>
                                </select>
                            </label>
                        </div>
                    </fieldset>
                    <fieldset class="mortgage-field-group">
                        <legend>"Monthly costs"</legend>
                        <div class="mortgage-field-grid mortgage-cost-grid">
                            <label for="mortgage-tax">"Annual property tax (USD)"
                                <input
                                    id="mortgage-tax"
                                    type="number"
                                    min="0"
                                    step="100"
                                    prop:value=move || annual_property_tax.get()
                                    on:input=move |event| set_annual_property_tax.set(event_target_value(&event))
                                />
                            </label>
                            <label for="mortgage-insurance">"Annual home insurance (USD)"
                                <input
                                    id="mortgage-insurance"
                                    type="number"
                                    min="0"
                                    step="100"
                                    prop:value=move || annual_insurance.get()
                                    on:input=move |event| set_annual_insurance.set(event_target_value(&event))
                                />
                            </label>
                            <label for="mortgage-hoa">"Monthly HOA fees (USD)"
                                <input
                                    id="mortgage-hoa"
                                    type="number"
                                    min="0"
                                    step="25"
                                    prop:value=move || monthly_hoa.get()
                                    on:input=move |event| set_monthly_hoa.set(event_target_value(&event))
                                />
                            </label>
                        </div>
                    </fieldset>
                </div>
                <aside class="mortgage-result-card" aria-label="Estimated payment summary">
                    <div class="mortgage-result-heading">
                        <p class="mortgage-result-eyebrow">"PAYMENT OVERVIEW"</p>
                        <button
                            class="admin-secondary mortgage-reset"
                            type="button"
                            on:click=move |_| {
                                let reset_price = initial_price.max(0);
                                set_price.set(reset_price.to_string());
                                set_down_payment.set((reset_price as f64 * 0.2).round().to_string());
                                set_down_payment_percent.set("20".to_owned());
                                set_annual_rate.set("6.5".to_owned());
                                set_term_years.set("30".to_owned());
                                set_annual_property_tax.set("0".to_owned());
                                set_annual_insurance.set("0".to_owned());
                                set_monthly_hoa.set("0".to_owned());
                            }
                        >
                            "Reset"
                        </button>
                    </div>
                    <div class="mortgage-breakdown" aria-live="polite">
                        {move || match estimate() {
                            Ok(estimate) => view! {
                                <div class="mortgage-total">
                                    <span>"Estimated monthly payment"</span>
                                    <strong>{format_currency(estimate.total_monthly)}</strong>
                                </div>
                                <dl>
                                    <div><dt>"Principal & interest"</dt><dd>{format_currency(estimate.principal_and_interest)}</dd></div>
                                    <div><dt>"Property tax"</dt><dd>{format_currency(estimate.property_tax)}</dd></div>
                                    <div><dt>"Home insurance"</dt><dd>{format_currency(estimate.insurance)}</dd></div>
                                    <div><dt>"HOA fees"</dt><dd>{format_currency(estimate.hoa)}</dd></div>
                                    <div><dt>"Estimated PMI"</dt><dd>{format_currency(estimate.pmi)}</dd></div>
                                    <div class="mortgage-loan-summary"><dt>"Loan amount"</dt><dd>{format_currency(estimate.loan_amount)}</dd></div>
                                    <div><dt>"Total interest over loan term"</dt><dd>{format_currency(estimate.total_interest)}</dd></div>
                                </dl>
                            }.into_any(),
                            Err(message) => view! {
                                <p class="mortgage-error" role="status">{message}</p>
                            }.into_any(),
                        }}
                    </div>
                    <p class="mortgage-disclaimer">
                        "Estimates only, not a loan offer or guarantee. PMI is approximated at 0.5% of the loan annually when the down payment is below 20%; actual costs vary. Confirm taxes, insurance, HOA dues, and loan terms with qualified providers."
                    </p>
                </aside>
            </div>
        </section>
    }
}

#[component]
pub fn MortgageCalculatorPage() -> impl IntoView {
    view! {
        <Title text="Mortgage Calculator | Najaf Ali Ahmadi Homes"/>
        {brand::canonical_url("/mortgage-calculator")
            .map(|url| view! { <CanonicalLink rel="canonical" href=url/> })}
        <Meta
            name="description"
            content="Estimate monthly home financing costs with an adjustable mortgage calculator. Results are estimates only."
        />
        <section class="info-hero">
            <div class="container">
                <p class="info-eyebrow">"PLAN WITH CLARITY"</p>
                <h1>"Mortgage calculator"</h1>
                <p>"Adjust the assumptions to estimate a monthly payment and loan interest."</p>
            </div>
        </section>
        <section class="mortgage-page-content">
            <div class="container">
                <MortgageCalculator initial_price=500_000/>
                <p class="mortgage-example-note">
                    "The calculator opens with an illustrative home price of $500,000. Replace it with your own estimate."
                </p>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::calculate_mortgage;

    #[test]
    fn estimates_zero_interest_and_monthly_costs() {
        let estimate = calculate_mortgage(120_000.0, 24_000.0, 0.0, 10.0, 1_200.0, 600.0, 100.0)
            .expect("valid mortgage inputs");

        assert_eq!(estimate.loan_amount, 96_000.0);
        assert_eq!(estimate.principal_and_interest, 96_000.0 / 120.0);
        assert_eq!(estimate.property_tax, 100.0);
        assert_eq!(estimate.insurance, 50.0);
        assert_eq!(estimate.hoa, 100.0);
        assert_eq!(estimate.pmi, 0.0);
        assert_eq!(estimate.total_interest, 0.0);
    }

    #[test]
    fn estimates_pmi_only_below_twenty_percent_down() {
        let below_threshold = calculate_mortgage(100_000.0, 19_999.0, 6.5, 30.0, 0.0, 0.0, 0.0)
            .expect("valid mortgage inputs");
        let at_threshold = calculate_mortgage(100_000.0, 20_000.0, 6.5, 30.0, 0.0, 0.0, 0.0)
            .expect("valid mortgage inputs");

        assert!(below_threshold.pmi > 0.0);
        assert_eq!(at_threshold.pmi, 0.0);
    }

    #[test]
    fn rejects_invalid_price_rate_and_negative_fees() {
        assert!(calculate_mortgage(0.0, 0.0, 6.5, 30.0, 0.0, 0.0, 0.0).is_err());
        assert!(calculate_mortgage(100_000.0, 20_000.0, 31.0, 30.0, 0.0, 0.0, 0.0).is_err());
        assert!(calculate_mortgage(100_000.0, 20_000.0, 6.5, 30.0, -1.0, 0.0, 0.0).is_err());
    }
}
