//! Assets compiled into the binary, so pages work without a `static/` folder.

use crate::showcase_nav::shared_styles;
use rullst::http::{HeaderValue, StatusCode, header};
use rullst::response::{IntoResponse, Response};
use std::sync::LazyLock;

const HTMX_JS: &str = include_str!("../static/htmx.js");
const CRAB_PNG: &[u8] = include_bytes!("../static/crab.png");
const RULLST_PNG: &[u8] = include_bytes!("../static/rullst.png");
const MANIFEST: &str = include_str!("../static/manifest.webmanifest");
static SHOWCASE_CSS: LazyLock<String> = LazyLock::new(shared_styles);

fn asset(content_type: &'static str, body: impl IntoResponse) -> Response {
    let mut response = body.into_response();
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=86400"),
    );
    response
}

pub async fn htmx() -> Response {
    asset("application/javascript; charset=utf-8", HTMX_JS)
}

pub async fn showcase_css() -> Response {
    asset("text/css; charset=utf-8", SHOWCASE_CSS.as_str())
}

pub async fn crab_png() -> Response {
    asset("image/png", CRAB_PNG)
}

pub async fn rullst_png() -> Response {
    asset("image/png", RULLST_PNG)
}

pub async fn manifest() -> Response {
    asset("application/manifest+json", MANIFEST)
}

pub async fn robots_txt() -> &'static str {
    "User-agent: *\nDisallow: /nexus\nDisallow: /studio\n"
}

pub async fn sitemap_xml() -> Response {
    let urls: String = crate::showcase_nav::DEMO_PAGES
        .iter()
        .map(|page| {
            format!(
                "<url><loc>https://showcase.rullst.win{}</loc></url>",
                page.path
            )
        })
        .collect();
    asset(
        "application/xml",
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">{urls}</urlset>"#
        ),
    )
}

/// `GET /wp-admin`: answers when the deception middleware lets a request through.
pub async fn honeypot_trap() -> Response {
    tracing::warn!("honeypot route /wp-admin was requested");
    (
        StatusCode::FORBIDDEN,
        "Access denied. This path is a honeypot; the request was recorded.",
    )
        .into_response()
}
