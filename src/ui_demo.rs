//! Server-rendered UI: `html!` control flow and htmx fragment swaps.

use crate::layout::{intro, page};
use rullst::extract::{Form, Query};
use rullst::html;
use rullst::html::Markup;
use rullst::response::Html;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tier {
    Core,
    Extension,
}

/// The twenty packages of a Rullst 13.1 release and their maturity tier.
pub const CRATES: &[(&str, Tier, &str)] = &[
    (
        "rullst",
        Tier::Core,
        "Umbrella facade: re-exports Core and, behind Cargo features, the other crates.",
    ),
    (
        "rullst-core",
        Tier::Core,
        "Server, routes!, queues, realtime SSE, and the CSRF, secure-header and WAF baseline.",
    ),
    (
        "rullst-orm",
        Tier::Core,
        "SQLx pool, Active Record and Repository patterns, schema builder and migrations.",
    ),
    (
        "rullst-security",
        Tier::Core,
        "RASP, secure headers, login jail, DLP, honeypots and RBAC.",
    ),
    (
        "rullst-macros",
        Tier::Core,
        "html!, #[require_role], #[memoize] and #[derive(Billable)].",
    ),
    (
        "rullst-orm-macros",
        Tier::Core,
        "#[derive(Orm)], Enum, Nexus and PersonalData derives.",
    ),
    (
        "cargo-rullst",
        Tier::Core,
        "The CLI: new, make:* generators, upgrade, doctor, footprint and deploy helpers.",
    ),
    (
        "rullst-auth",
        Tier::Extension,
        "Argon2 password hashing, encrypted sessions, passkeys and RBAC helpers.",
    ),
    (
        "rullst-ai",
        Tier::Extension,
        "LLM client for Gemini, OpenAI, Claude and OpenAI-compatible APIs, with a prompt filter and PII masking.",
    ),
    (
        "rullst-capital",
        Tier::Extension,
        "Billing contracts, Stripe and InfinitePay adapters, webhook verification, quotas and invoices.",
    ),
    (
        "rullst-connect",
        Tier::Extension,
        "OAuth2/OIDC and social sign-in providers.",
    ),
    (
        "rullst-messaging",
        Tier::Extension,
        "Broker-neutral envelopes, retries and dead letters, a local broker and a Redis Streams adapter.",
    ),
    (
        "rullst-iot",
        Tier::Extension,
        "no_std telemetry helpers, MQTT 5 and CoAP encoders, signed OTA manifest verification.",
    ),
    (
        "rullst-privacy",
        Tier::Extension,
        "Optional age policies, signed attestations and versioned consent stores.",
    ),
    (
        "rullst-mail",
        Tier::Extension,
        "Templated email over Resend, AWS SES, SendPulse and SMTP.",
    ),
    (
        "rullst-studio",
        Tier::Extension,
        "The developer control room, fed by real runtime telemetry.",
    ),
    (
        "rullst-nexus",
        Tier::Extension,
        "An admin panel generated from ORM models, with an optional AI assistant.",
    ),
    (
        "rullst-labs",
        Tier::Extension,
        "Contracts for an application-owned code runner; Labs never runs learner code itself.",
    ),
    (
        "rullst-media",
        Tier::Extension,
        "Bunny Stream lifecycle and upload grants; its S3/R2 adapter is tested offline only.",
    ),
    (
        "rullst-supervision",
        Tier::Extension,
        "Exam and parental supervision contracts; no media model is included.",
    ),
];

const MAX_COUNT: i64 = 1_000;

#[derive(serde::Deserialize)]
pub struct CounterForm {
    pub count: i64,
    pub step: i64,
}

#[derive(serde::Deserialize, Default)]
pub struct CrateQuery {
    #[serde(default)]
    pub q: String,
}

/// The counter fragment. Its state travels in `hx-vals`, so the server keeps none.
pub fn counter(count: i64) -> Markup {
    html! {
        <div id="counter" class="counter">
            <button class="btn" hx-post="/ui/counter" hx-target="#counter" hx-swap="outerHTML"
                hx-vals={format!(r#"{{"count":{count},"step":-1}}"#)} disabled?={count <= -MAX_COUNT}>"−"</button>
            <output class="counter-value" aria-live="polite">{count}</output>
            <button class="btn" hx-post="/ui/counter" hx-target="#counter" hx-swap="outerHTML"
                hx-vals={format!(r#"{{"count":{count},"step":1}}"#)} disabled?={count >= MAX_COUNT}>"+"</button>
            <span class="pill">
                @match count {
                    0 => { "zero" }
                    n if n % 2 == 0 => { "even" }
                    _ => { "odd" }
                }
            </span>
        </div>
    }
}

/// The filtered crate table, rendered with `@for`, `@if` and `@match`.
pub fn crate_table(query: &str) -> Markup {
    let needle = query.trim().to_lowercase();
    let rows: Vec<_> = CRATES
        .iter()
        .filter(|(name, _, summary)| {
            needle.is_empty() || name.contains(&needle) || summary.to_lowercase().contains(&needle)
        })
        .collect();
    html! {
        <div id="crate-table">
            <p class="muted">{rows.len()} " of " {CRATES.len()} " packages"</p>
            @if rows.is_empty() {
                <p class="empty-state">"No package matches “" {query} "”."</p>
            } @else {
                <table class="data-table">
                    <thead><tr><th>Package</th><th>Tier</th><th>What it does</th></tr></thead>
                    <tbody>
                        @for (name, tier, summary) in rows {
                            <tr>
                                <td><code>{*name}</code></td>
                                <td>
                                    @match tier {
                                        Tier::Core => { <span class="feature-tag tag-orm">Core</span> }
                                        Tier::Extension => { <span class="feature-tag tag-cap">Extension</span> }
                                    }
                                </td>
                                <td>{*summary}</td>
                            </tr>
                        }
                    </tbody>
                </table>
            }
        </div>
    }
}

const COUNTER_SOURCE: &str = r##"html! {
    <div id="counter" class="counter">
        <button hx-post="/ui/counter" hx-target="#counter" hx-swap="outerHTML"
            hx-vals={format!(r#"{{"count":{count},"step":1}}"#)}
            disabled?={count >= MAX_COUNT}>"+"</button>
        <output class="counter-value">{count}</output>
        <span class="pill">
            @match count {
                0 => { "zero" }
                n if n % 2 == 0 => { "even" }
                _ => { "odd" }
            }
        </span>
    </div>
}"##;

/// `GET /ui`
pub async fn ui_page(Query(query): Query<CrateQuery>) -> Html<Markup> {
    let body = html! {
        {intro("Server-rendered UI with html! and htmx", "rullst-macros", "tag-orm", html! {
            <p>
                <code>"html!"</code> " checks the markup at compile time and returns " <code>Markup</code> ", which
                other " <code>"html!"</code> " calls embed without escaping it again; every other value is escaped.
                htmx swaps the fragments the server renders, so these demos need no JavaScript of their own."
            </p>
        })}
        <section class="card">
            <h2 class="card-title">"Stateless counter"</h2>
            <p class="muted">
                "Each click posts the current value in " <code>"hx-vals"</code> " (JSON written by "
                <code>"html!"</code> ", which since 13.1 writes " <code>"{}"</code> " for a dynamic value starting
                with " <code>"js:"</code> "); the handler answers with the new fragment. The value is limited to ±"
                {MAX_COUNT} "."
            </p>
            {counter(0)}
            <details>
                <summary>"The fragment's source"</summary>
                <pre class="code-block">{COUNTER_SOURCE}</pre>
            </details>
        </section>
        <section class="card">
            <h2 class="card-title">"Live search over the 13.1 packages"</h2>
            <p class="muted">
                "Typing sends " <code>"GET /ui/crates?q=…"</code> " after a 300 ms pause; the table is rendered with "
                <code>"@for"</code> ", " <code>"@if"</code> " and " <code>"@match"</code> ". Tiers follow Rullst's maturity
                decision: Core crates serve every application, Extension crates are optional and supported."
            </p>
            <input type="search" name="q" value={&query.q} placeholder="Filter packages, e.g. auth or Stripe"
                aria-label="Filter packages" hx-get="/ui/crates" hx-trigger="input changed delay:300ms, search"
                hx-target="#crate-table" hx-swap="outerHTML" class="search-input" />
            {crate_table(&query.q)}
        </section>
    };
    page("html! and htmx", "/ui", body)
}

/// `POST /ui/counter`
pub async fn counter_step(Form(form): Form<CounterForm>) -> Markup {
    let step = form.step.clamp(-1, 1);
    counter(form.count.saturating_add(step).clamp(-MAX_COUNT, MAX_COUNT))
}

/// `GET /ui/crates`
pub async fn crates_fragment(Query(query): Query<CrateQuery>) -> Markup {
    crate_table(&query.q)
}
