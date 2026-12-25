//! `Rullst.toml` against the security layers `Server` applies in production.

use rullst::body::Body;
use rullst::config::{BehaviorVersion, Environment, RullstConfig};
use rullst::extract::{ConnectInfo, Extension};
use rullst::http::{Request, StatusCode, header};
use rullst::routing::AxumRouter;
use std::net::SocketAddr;
use tower::ServiceExt;

/// Questions about code that the 13.1 WAF rules refuse in other fields, as
/// they are written in a URL-encoded form.
const CODE: [&str; 2] = [
    "What+does+window.onload+%3D+init+do%3F",
    "Can+html%21+render+%3Csvg+viewBox%3D%220+0+10+10%22%3E+icons%3F",
];

fn config() -> RullstConfig {
    let config = RullstConfig::from_toml(include_str!("../Rullst.toml")).expect("Rullst.toml");
    config.validate().expect("valid settings");
    config
}

/// The status of `field=encoded` posted to `path` in production; the handler
/// behind the security layers always answers 200.
async fn status(path: &str, field: &str, encoded: &str) -> StatusCode {
    let config = config();
    let app = AxumRouter::new().fallback(|| async { "ok" });
    let app =
        rullst::security::apply_security_baseline(app, config.security, Environment::Production)
            .expect("security layers")
            .layer(Extension(config.app.behavior));
    let token = rullst::security::generate_csrf_token();
    let mut request = Request::post(path)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .header(header::COOKIE, format!("rullst_csrf={token}"))
        .header("X-CSRF-Token", &token)
        .body(Body::from(format!("{field}={encoded}")))
        .expect("request");
    let peer = SocketAddr::from(([192, 0, 2, 45], 4242));
    request.extensions_mut().insert(ConnectInfo(peer));
    app.oneshot(request).await.expect("response").status()
}

#[tokio::test]
async fn code_questions_pass_only_in_the_exempt_fields() {
    assert_eq!(config().app.behavior, BehaviorVersion::V13_1);
    let exempt = config().security.waf_body_exempt_fields;
    assert!(exempt.contains_key("/api/lms-chat"));
    for (route, fields) in exempt {
        let path = route.replace("{id}", "7");
        for text in CODE {
            for field in &fields {
                assert_eq!(status(&path, field, text).await, StatusCode::OK, "{route}");
            }
            let other = status(&path, "other", text).await;
            assert_eq!(other, StatusCode::FORBIDDEN, "{route}");
        }
    }
}
