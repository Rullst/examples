//! Security: the baseline `Server` applies, and rullst-security fixtures.

use crate::layout::{intro, page};
use rullst::config::{Environment, RullstConfig};
use rullst::extract::Query;
use rullst::html;
use rullst::html::Markup;
use rullst::response::Html;
use rullst::security::SecurityStore;
use rullst::security::runtime::dlp::mask_response_payload;
use rullst::security::runtime::login_guard::LoginGuard;
use rullst::security::runtime::rasp::RaspInspector;
use rullst::security::runtime::timing_guard::{TimingGuardConfig, equalize_response_time};
use std::time::{Duration, Instant};

#[derive(serde::Deserialize, Default)]
pub struct SecurityTestQuery {
    pub test: Option<String>,
}

pub const DEMO_LOGIN_IDENTITY: &str = "security-demo@example.test";
const SQLI_FIXTURE: &str = "' OR '1'='1";
const TRAVERSAL_FIXTURE: &str = "../../../../etc/passwd";
const DLP_FIXTURE: &[u8] = b"Database URL: postgres://demo:demo-secret@localhost/blog";

const FIXTURES: &[(&str, &str)] = &[
    ("sqli", "RASP: SQL injection"),
    ("traversal", "RASP: path traversal"),
    ("dlp", "DLP: mask a database password"),
    ("jail", "Login jail"),
    ("timing", "Timing guard"),
];

fn inspect_and_record_rasp_fixture(payload: &str) -> bool {
    let detected = RaspInspector::inspect_body(payload, "text/plain");
    if detected {
        SecurityStore::global().record_rasp_interception(false, false, true);
    }
    detected
}

fn result(ok: bool, heading: &str, detail: String) -> Markup {
    html! {
        <div class={if ok { "result result-good" } else { "result result-bad" }} role="status">
            <h3>{heading}</h3>
            <pre class="code-block">{detail}</pre>
        </div>
    }
}

/// Runs one server-side fixture. No payload comes from the request.
pub async fn run_fixture(test: &str) -> Option<Markup> {
    let markup = match test {
        "sqli" | "traversal" => {
            let payload = if test == "sqli" {
                SQLI_FIXTURE
            } else {
                TRAVERSAL_FIXTURE
            };
            let detected = inspect_and_record_rasp_fixture(payload);
            result(
                !detected,
                "RaspInspector::inspect_body",
                format!(
                    "Fixture: {payload}\nDetected: {detected}\nA RASP event was recorded in the security store; the fixture never reached a database or the filesystem."
                ),
            )
        }
        "dlp" => {
            let (sanitized, masked) = mask_response_payload(DLP_FIXTURE);
            result(
                true,
                "mask_response_payload",
                format!(
                    "Fixture: postgres://demo:<password>@localhost/blog\nMasked: {masked}\nOutput: {}",
                    String::from_utf8_lossy(&sanitized)
                ),
            )
        }
        "jail" => {
            let guard = LoginGuard::global();
            guard.record_login_success(DEMO_LOGIN_IDENTITY);
            let delays: Vec<String> = (0..guard.max_failures)
                .map(|_| {
                    guard
                        .record_login_failure(DEMO_LOGIN_IDENTITY)
                        .as_secs()
                        .to_string()
                })
                .collect();
            let jailed = guard.is_jailed(DEMO_LOGIN_IDENTITY);
            result(
                true,
                "LoginGuard",
                format!(
                    "{} failed sign-ins for a fixed demo identity\nDelay decided after each failure (seconds): {}\nJailed: {jailed}\nThe demo records the decisions without sleeping for them.",
                    guard.max_failures,
                    delays.join(", ")
                ),
            )
        }
        "timing" => {
            let start = Instant::now();
            equalize_response_time(TimingGuardConfig::default(), || async {
                tokio::time::sleep(Duration::from_millis(2)).await;
            })
            .await;
            result(
                true,
                "equalize_response_time",
                format!(
                    "A 2 ms lookup answered after {:.2?}: the guard pads a fast answer to its minimum duration plus jitter. It reduces one timing signal; it does not prove the absence of others.",
                    start.elapsed()
                ),
            )
        }
        _ => return None,
    };
    Some(markup)
}

fn baseline() -> Markup {
    let environment = rullst::config::project_environment();
    let enforcing = environment
        .as_ref()
        .is_ok_and(|environment| environment.requires_secure_defaults());
    let environment_name = match environment {
        Ok(Environment::Production) => "production",
        Ok(Environment::Staging) => "staging",
        Ok(Environment::Test) => "test",
        Ok(_) => "development",
        Err(_) => "invalid",
    };
    let behavior = RullstConfig::global().app.behavior.as_str();
    html! {
        <section class="card">
            <h2 class="card-title">"The baseline on every request " <span class="feature-tag tag-sec">"rullst-core"</span></h2>
            <p class="muted">
                "This deployment runs in " <strong>{environment_name}</strong> " with " <code>"[app] behavior = \"" {behavior} "\""</code> ".
                The WAF rules that " <code>"behavior = \"13.1\""</code> " adds are not enabled here: they also refuse ordinary
                code that visitors type into these forms, such as " <code>"window.onload = init"</code> " or an inline SVG icon
                (Rullst issue #1007)."
            </p>
            <ul class="feature-list">
                <li><strong>"CSRF"</strong> <span>"A double-submit cookie: every form and htmx request on these pages carries the token, masked per response. A POST without it gets 403."</span></li>
                <li><strong>"Secure headers"</strong> <span>"Content-Security-Policy from " <code>"[security] csp"</code> " in Rullst.toml, X-Content-Type-Options, frame and referrer policies."</span></li>
                <li><strong>"WAF"</strong>
                    @if enforcing {
                        <span>"Enforcing: a request whose path, query, cookies, Referer or body matches an attack signature gets 403 before any handler runs."</span>
                    } @else {
                        <span>"Logging only: in development the WAF logs the rule it would apply instead of refusing the request."</span>
                    }
                </li>
            </ul>
        </section>
    }
}

/// `GET /security-demo`
pub async fn security_page(Query(query): Query<SecurityTestQuery>) -> Html<Markup> {
    let outcome = match query.test.as_deref() {
        Some(test) => run_fixture(test).await,
        None => None,
    };
    let body = html! {
        {intro("Security", "rullst-security", "tag-sec", html! {
            <p>
                "Rullst's " <code>Server</code> " applies a security baseline to every route, and "
                <code>"rullst-security"</code> " adds runtime defences an application calls itself. The buttons
                below run fixed payloads on the server; nothing you type is involved, so the WAF does not refuse
                them. Every event is recorded in the process's security store, which Studio and Nexus read."
            </p>
        })}
        {baseline()}
        <section class="card">
            <h2 class="card-title">"Runtime defences"</h2>
            <div class="button-row">
                @for (test, label) in FIXTURES {
                    <a class="btn" href={format!("/security-demo?test={test}#result")}>{*label}</a>
                }
                <a class="btn btn-danger" href="/wp-admin">"Open the honeypot (/wp-admin)"</a>
            </div>
            <div id="result">
                @if let Some(outcome) = outcome {
                    {outcome}
                }
            </div>
            <p class="note">
                "The honeypot answers 403 and records the visit. Since 13.1, a trap opened by a person's own
                navigation (a click, which browsers mark with Sec-Fetch headers) is recorded without banning the
                address; other requests to it still ban the address for a while."
            </p>
        </section>
    };
    page("Security", "/security-demo", body)
}
