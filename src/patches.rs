//! Response patches for the mounted Nexus and Studio pages: privacy links and
//! Nexus's mobile sidebar. Both patch HTML bodies only and leave others alone.

use rullst::extract::Request;
use rullst::http::{StatusCode, header};
use rullst::middleware::Next;
use rullst::response::{IntoResponse, Response};

const MAX_PATCHED_BODY: usize = 2 * 1024 * 1024;
const PRIVACY_LINKS: &str = r#"<p style="padding:12px 20px;font-size:12px;"><a href="/privacy" style="color:#94a3b8">Privacy notice</a> · <a href="/cookies" style="color:#94a3b8">Cookies &amp; storage</a></p>"#;
const NEXUS_MOBILE_PATCH: &str = include_str!("../static/nexus-mobile-patch.html");
const NEXUS_RESPONSIVE_CSS: &str = include_str!("../static/nexus-responsive.css");

fn is_html(response: &Response) -> bool {
    response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("text/html"))
}

/// Buffers an HTML response, applies `patch` and drops the stale length.
async fn patch_html(response: Response, patch: impl FnOnce(&str) -> String) -> Response {
    if !is_html(&response) {
        return response;
    }
    let (mut parts, body) = response.into_parts();
    let Ok(bytes) = rullst::body::to_bytes(body, MAX_PATCHED_BODY).await else {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Response too large to patch",
        )
            .into_response();
    };
    let patched = patch(&String::from_utf8_lossy(&bytes));
    parts.headers.remove(header::CONTENT_LENGTH);
    Response::from_parts(parts, rullst::server::Body::from(patched))
}

/// Adds the privacy links to Studio pages.
pub async fn studio_patch(request: Request, next: Next) -> Response {
    let response = next.run(request).await;
    patch_html(response, |html| {
        html.replacen("</body>", &format!("{PRIVACY_LINKS}</body>"), 1)
    })
    .await
}

/// Adds the privacy links and the mobile sidebar controls to Nexus pages.
pub async fn nexus_patch(request: Request, next: Next) -> Response {
    let response = next.run(request).await;
    patch_html(response, |html| {
        if !html.contains("nexus-sidebar") {
            return html.to_owned();
        }
        html.replacen(
            "<div class=\"nexus-version\">",
            &format!("{PRIVACY_LINKS}<div class=\"nexus-version\">"),
            1,
        )
        .replacen(
            "</body>",
            &format!("<style>{NEXUS_RESPONSIVE_CSS}</style>{NEXUS_MOBILE_PATCH}</body>"),
            1,
        )
    })
    .await
}
