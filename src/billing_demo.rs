//! rullst-capital: one-off checkouts with the Stripe and InfinitePay adapters
//! in offline mock mode.

use crate::layout::{intro, page};
use rullst::capital::providers::{InfinitePayProvider, StripeProvider};
use rullst::capital::{
    BillingProvider, CapitalError, OneOffCheckoutRequest, OneOffPaymentState, PaymentNotification,
};
use rullst::extract::{Extension, Form};
use rullst::html;
use rullst::html::Markup;
use rullst::http::Uri;
use rullst::response::Html;
use rullst::security::CsrfToken;

/// Explicit `mock_` credentials select Capital's offline fixtures in every
/// environment: no request reaches Stripe or InfinitePay.
const STRIPE_MOCK_KEY: &str = "mock_showcase_stripe";
const STRIPE_MOCK_WEBHOOK_SECRET: &str = "mock_showcase_webhook";
const INFINITEPAY_MOCK_HANDLE: &str = "mock_showcase";
const RETURN_URL: &str = "https://showcase.rullst.win/pricing";

/// The products on sale, priced on the server in BRL cents.
pub const PRODUCTS: &[(&str, &str, u64, u32)] = &[
    ("seat", "Rust workshop seat", 4_990, 1),
    ("team", "Rust workshop, team of five", 4_990, 5),
];

#[derive(serde::Deserialize)]
pub struct CheckoutForm {
    pub provider: String,
    pub product: String,
}

/// Formats BRL cents as `R$ 1.234,56`.
pub fn format_brl(minor: u64) -> String {
    let reais = (minor / 100).to_string();
    let mut grouped = String::new();
    for (index, digit) in reais.chars().enumerate() {
        if index > 0 && (reais.len() - index).is_multiple_of(3) {
            grouped.push('.');
        }
        grouped.push(digit);
    }
    format!("R$ {grouped},{:02}", minor % 100)
}

/// Creates the checkout and confirms it at the source, as a real integration
/// does after the provider's notification arrives.
async fn checkout_with(
    provider: &impl BillingProvider,
    request: &OneOffCheckoutRequest,
) -> Result<Markup, CapitalError> {
    let checkout = provider.create_one_off_checkout(request).await?;
    let mut notification = PaymentNotification::new(request.reference())?;
    if let Some(session_id) = checkout.session_id() {
        notification = notification.with_transaction_id(session_id)?;
    }
    let payment = provider
        .confirm_one_off_payment(request, &notification)
        .await?;
    Ok(html! {
        <div class="result result-good" role="status">
            <h3>{provider.name()} " · offline fixture"</h3>
            <ul class="feature-list">
                <li><strong>"Reference"</strong> <span><code>{request.reference()}</code></span></li>
                <li><strong>"Total"</strong> <span>{format_brl(request.total_amount_minor())} " (" {request.quantity()} " × " {format_brl(request.unit_amount_minor())} ")"</span></li>
                <li><strong>"Checkout URL"</strong> <span><code>{checkout.url()}</code> " — a reserved " <code>".invalid"</code> " host, shown as text, never opened"</span></li>
                <li><strong>"Mock"</strong> <span>{checkout.is_mock()}</span></li>
                <li><strong>"Confirmation"</strong>
                    @match payment.state() {
                        OneOffPaymentState::Paid => { <span>"paid"</span> }
                        OneOffPaymentState::Unpaid => { <span>"unpaid"</span> }
                        OneOffPaymentState::Mock => { <span><code>"OneOffPaymentState::Mock"</code> " — a fixture never proves a payment"</span> }
                        _ => { <span>"unknown"</span> }
                    }
                </li>
            </ul>
        </div>
    })
}

/// Runs the checkout flow for a provider (`stripe` or `infinitepay`) and product.
pub async fn simulate(provider: &str, product: &str) -> Markup {
    let Some((key, description, unit_minor, quantity)) =
        PRODUCTS.iter().find(|(key, ..)| *key == product)
    else {
        return html! { <p class="result result-bad">"Unknown product."</p> };
    };
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    let request = OneOffCheckoutRequest::new(
        format!("showcase-{key}-{nanos}"),
        *unit_minor,
        "BRL",
        *description,
        format!("{RETURN_URL}?status=success"),
        format!("{RETURN_URL}?status=cancelled"),
    )
    .and_then(|request| request.with_quantity(*quantity));
    let outcome = match (provider, request) {
        (_, Err(error)) => Err(error),
        ("stripe", Ok(request)) => {
            let stripe = StripeProvider::new(STRIPE_MOCK_KEY, STRIPE_MOCK_WEBHOOK_SECRET);
            checkout_with(&stripe, &request).await
        }
        ("infinitepay", Ok(request)) => {
            match InfinitePayProvider::checkout(INFINITEPAY_MOCK_HANDLE) {
                Ok(infinitepay) => checkout_with(&infinitepay, &request).await,
                Err(error) => Err(error),
            }
        }
        _ => return html! { <p class="result result-bad">"Unknown provider."</p> },
    };
    outcome.unwrap_or_else(|error| {
        tracing::warn!(%error, "checkout fixture failed");
        html! { <p class="result result-bad">"The checkout fixture failed; the error was logged."</p> }
    })
}

fn configured_saas_url() -> Option<String> {
    let value = std::env::var("SAAS_BLUEPRINT_URL").ok()?;
    let value = value.trim();
    if value.len() > 2048 || value.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    let uri = value.parse::<Uri>().ok()?;
    let authority = uri.authority()?;
    if uri.scheme_str() != Some("https") || authority.as_str().contains('@') {
        return None;
    }
    Some(value.to_owned())
}

/// `GET /pricing`
pub async fn pricing_page(Extension(csrf_token): Extension<CsrfToken>) -> Html<Markup> {
    let saas_url = configured_saas_url();
    let body = html! {
        {intro("Capital checkout", "rullst-capital", "tag-cap", html! {
            <p>
                "Capital's provider-neutral one-off checkout: the server prices the order in minor units
                (" <code>OneOffCheckoutRequest</code> "), the adapter creates the checkout, and the payment
                counts only after " <code>confirm_one_off_payment</code> " reads it back from the provider.
                Rullst 13 ships two adapters, Stripe and InfinitePay; other gateways are application code on
                the same traits."
            </p>
            <p class="note">
                "This page runs both adapters with explicit " <code>"mock_"</code> " credentials, their offline
                fixtures: no request reaches a provider, no checkout page opens and no money moves."
            </p>
        })}
        <section class="card">
            <h2 class="card-title">"Create and confirm a checkout"</h2>
            <form method="post" action="/checkout" hx-post="/checkout" hx-target="#checkout-result" class="form-panel">
                <input type="hidden" name="_token" value={csrf_token.as_str()} />
                <fieldset>
                    <legend>"Adapter"</legend>
                    <label><input type="radio" name="provider" value="stripe" checked /> " Stripe (card checkout)"</label>
                    <label><input type="radio" name="provider" value="infinitepay" /> " InfinitePay (Pix and card payment links, BRL)"</label>
                </fieldset>
                <fieldset>
                    <legend>"Product"</legend>
                    @for (key, description, unit_minor, quantity) in PRODUCTS {
                        <label>
                            <input type="radio" name="product" value={*key} checked?={*key == "seat"} />
                            " " {*description} " — " {format_brl(unit_minor * u64::from(*quantity))}
                        </label>
                    }
                </fieldset>
                <button type="submit" class="btn btn-emerald">"Run the offline checkout"</button>
            </form>
            <div id="checkout-result" aria-live="polite"></div>
        </section>
        @if let Some(url) = saas_url {
            <section class="card">
                <h2 class="card-title">"A deployed Stripe integration"</h2>
                <p class="muted">"The SaaS blueprint's staging environment runs a Stripe checkout in Stripe Test Mode on PostgreSQL: test data only, no real charge."</p>
                <a href={url} target="_blank" rel="noopener noreferrer" class="btn">"Open the SaaS blueprint"</a>
            </section>
        }
    };
    page("Capital checkout", "/pricing", body)
}

/// `POST /checkout`
pub async fn checkout(Form(form): Form<CheckoutForm>) -> Markup {
    simulate(&form.provider, &form.product).await
}
