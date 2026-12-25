//! The Rullst Showcase: a public demo application of the Rullst framework.

pub mod ai_demo;
pub mod assets;
pub mod billing_demo;
pub mod copilot;
pub mod db;
pub mod layout;
pub mod patches;
pub mod posts;
pub mod privacy;
pub mod repository_demo;
pub mod security_demo;
pub mod showcase_nav;
pub mod ui_demo;

#[cfg(test)]
mod tests;

use rullst::http::{HeaderValue, header};
use rullst::nexus::{Nexus, NexusAuthPolicy, NexusVerifiedTls};
use rullst::response::Response;
use rullst::security::TenantMembership;
use rullst::{Router, routes};

pub type AppError = Box<dyn std::error::Error + Send + Sync>;

/// HTML is never cached, and no page sends a `Referer` to other sites.
async fn page_headers(mut response: Response) -> Response {
    let headers = response.headers_mut();
    let html = headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("text/html"));
    if html {
        headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    response
}

/// The application router, with Nexus and Studio behind the administrator
/// policy read from `NEXUS_ADMIN_USERNAME` and `NEXUS_ADMIN_PASSWORD`.
pub fn router() -> Result<Router, AppError> {
    let username = std::env::var("NEXUS_ADMIN_USERNAME").unwrap_or_else(|_| "admin".to_string());
    let password = std::env::var("NEXUS_ADMIN_PASSWORD")
        .map_err(|_| "NEXUS_ADMIN_PASSWORD must be set (at least 16 characters)")?;
    router_with_nexus_auth(NexusAuthPolicy::basic(username, password)?)
}

pub fn router_with_nexus_auth(nexus_auth: NexusAuthPolicy) -> Result<Router, AppError> {
    use blueprint_ai::admin::{Blueprint, Surface, integrate};

    let tenants =
        rullst::TenantConfig::new(rullst::TenantStrategy::Header).with_header_name("X-Tenant-ID");
    // Demo fixture standing in for authenticated membership: a real application
    // derives the tenants a request may use from its verified session.
    let membership =
        TenantMembership::try_new(["community", "tenant-enterprise", "tenant-startup"])?
            .with_default("community")?;

    let nexus = Nexus::new()
        .with_auth_policy(nexus_auth.clone())
        .with_brand("Rullst Showcase")
        .register::<posts::Post>()
        .try_build()?
        .layer(rullst::middleware::from_fn(patches::nexus_patch));
    let studio = rullst::studio::data_browser::router()
        .layer(rullst::middleware::from_fn(patches::studio_patch));
    // The same administrator policy protects Nexus, Studio and their assistants.
    let nexus = integrate(nexus, &nexus_auth, Blueprint::Showcase, Surface::Nexus)?;
    let studio = integrate(studio, &nexus_auth, Blueprint::Showcase, Surface::Studio)?;

    rullst::security::runtime::register_deception_trap("/wp-admin");

    let router = routes![
        get("/" => posts::index),
        post("/posts" => posts::store),
        get("/ui" => ui_demo::ui_page),
        post("/ui/counter" => ui_demo::counter_step),
        get("/ui/crates" => ui_demo::crates_fragment),
        get("/posts/repository" => repository_demo::repository_page),
        get("/security-demo" => security_demo::security_page),
        get("/ai-assistant" => ai_demo::ai_page),
        post("/ai-assistant/inspect" => ai_demo::inspect_handler),
        get("/pricing" => billing_demo::pricing_page),
        post("/checkout" => billing_demo::checkout),
        post("/api/showcase-chat" => copilot::chat_api),
        get("/privacy" => privacy::privacy_page),
        get("/cookies" => privacy::cookies_page),
        get("/wp-admin" => assets::honeypot_trap),
        get("/static/htmx.js" => assets::htmx),
        get("/static/showcase.css" => assets::showcase_css),
        get("/static/crab.png" => assets::crab_png),
        get("/static/rullst.png" => assets::rullst_png),
        get("/favicon.ico" => assets::rullst_png),
        get("/manifest.webmanifest" => assets::manifest),
        get("/robots.txt" => assets::robots_txt),
        get("/sitemap.xml" => assets::sitemap_xml),
    ]
    .nest_axum("/nexus", nexus)
    .nest_axum("/studio", studio)
    .merge_axum(rullst::health::health_router())
    .layer(rullst::middleware::map_response(page_headers))
    .layer(rullst::extract::Extension(
        NexusVerifiedTls::from_trusted_tls_termination(),
    ))
    .layer(rullst::tenant_layer(tenants))
    .layer(rullst::extract::Extension(membership))
    .layer(rullst::middleware::from_fn(
        rullst::security::runtime::deception_trap_middleware,
    ));
    Ok(router)
}
