use super::*;
use base64::Engine;
use rullst_core::extract::ConnectInfo;
use rullst_core::http::Method;
use rullst_core::server::Body;
use std::net::SocketAddr;
use tower::ServiceExt;

fn app(blueprint: Blueprint, surface: Surface) -> Router {
    let policy = NexusAuthPolicy::basic("test-admin", "test-only-long-password").unwrap();
    let native = Router::new().route(
        "/",
        get(|| async { Html("<html><body>Native panel</body></html>") }),
    );
    Router::new()
        .nest(
            surface.prefix(),
            integrate(native, &policy, blueprint, surface).unwrap(),
        )
        .layer(Extension(
            rullst_nexus::NexusVerifiedTls::from_trusted_tls_termination(),
        ))
}

#[tokio::test]
async fn cloud_is_off_without_explicit_choice() {
    let response = app(Blueprint::Lms, Surface::Nexus)
        .oneshot(request(
            "/nexus/copilot/query",
            Method::POST,
            true,
            Some("https://example.test"),
            true,
            "message=Explain+this+panel&_token=test-csrf-token",
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = to_bytes(response.into_body(), 65536).await.unwrap();
    let html = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(html.contains("No message was sent to an external AI provider"));
}

fn request(
    path: &str,
    method: Method,
    auth: bool,
    origin: Option<&str>,
    custom: bool,
    body: &str,
) -> Request {
    let mut builder = Request::builder()
        .uri(path)
        .method(method)
        .header(header::HOST, "example.test");
    if auth {
        let credentials =
            base64::engine::general_purpose::STANDARD.encode("test-admin:test-only-long-password");
        builder = builder.header(header::AUTHORIZATION, format!("Basic {credentials}"));
    }
    if let Some(origin) = origin {
        builder = builder.header(header::ORIGIN, origin);
        builder = builder.header(
            "sec-fetch-site",
            if origin == "https://example.test" {
                "same-origin"
            } else {
                "cross-site"
            },
        );
    }
    if custom {
        builder = builder
            .header("x-rullst-ai", "1")
            .header("x-csrf-token", "test-csrf-token")
            .header(header::COOKIE, "rullst_csrf=test-csrf-token");
        if origin.is_none() {
            builder = builder.header("sec-fetch-site", "same-origin");
        }
    }
    let mut request = builder
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(body.to_owned()))
        .unwrap();
    request.extensions_mut().insert(ConnectInfo(
        "192.0.2.11:4242".parse::<SocketAddr>().unwrap(),
    ));
    request
}

#[tokio::test]
async fn all_six_admin_assistants_are_authenticated_and_contextual() {
    for blueprint in [Blueprint::Showcase, Blueprint::Portfolio, Blueprint::Lms] {
        for surface in [Surface::Nexus, Surface::Studio] {
            let router = app(blueprint, surface);
            let path = format!("{}{}", surface.prefix(), surface.page());
            let denied = router
                .clone()
                .oneshot(request(&path, Method::GET, false, None, false, ""))
                .await
                .unwrap();
            assert_eq!(denied.status(), StatusCode::UNAUTHORIZED);
            let response = router
                .clone()
                .oneshot(request(&path, Method::GET, true, None, false, ""))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
            let body = to_bytes(response.into_body(), 65536).await.unwrap();
            let html = String::from_utf8(body.to_vec()).unwrap();
            assert!(html.contains(blueprint.name()));
            assert!(html.contains(&format!("{}/copilot/query", surface.prefix())));
            assert!(html.contains("name=\"_token\" value=\""));
            assert!(!html.contains("Portuguese"));
            assert!(!html.contains("Voltar"));
            assert!(!html.contains("test-only-long-password"));
            // New endpoints fall back through the native router but must still
            // pass the same policy, including assets and direct query requests.
            for route in ["/copilot/query", "/copilot.js"] {
                let path = format!("{}{route}", surface.prefix());
                let denied = router
                    .clone()
                    .oneshot(request(
                        &path,
                        Method::POST,
                        false,
                        Some("https://example.test"),
                        true,
                        "message=Hello",
                    ))
                    .await
                    .unwrap();
                assert_eq!(denied.status(), StatusCode::UNAUTHORIZED);
            }
        }
    }
}

#[tokio::test]
async fn rejects_csrf_and_oversized_input_before_inference() {
    for surface in [Surface::Nexus, Surface::Studio] {
        let router = app(Blueprint::Lms, surface);
        let path = format!("{}/copilot/query", surface.prefix());
        for (origin, custom) in [
            (Some("https://evil.test"), true),
            (Some("https://example.test.evil.test"), true),
            (Some("http://example.test"), true),
            (Some("https://example.test"), false),
        ] {
            let response = router
                .clone()
                .oneshot(request(
                    &path,
                    Method::POST,
                    true,
                    origin,
                    custom,
                    "message=Hello",
                ))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::FORBIDDEN);
        }
        for (body, expected) in [
            ("message= ".to_string(), StatusCode::BAD_REQUEST),
            (
                format!("message={}", "x".repeat(1201)),
                StatusCode::BAD_REQUEST,
            ),
            (
                format!("message={}", "x".repeat(9000)),
                StatusCode::PAYLOAD_TOO_LARGE,
            ),
        ] {
            let response = router
                .clone()
                .oneshot(request(
                    &path,
                    Method::POST,
                    true,
                    Some("https://example.test"),
                    true,
                    &body,
                ))
                .await
                .unwrap();
            assert_eq!(response.status(), expected);
        }
    }
}

#[tokio::test]
async fn protects_legacy_endpoints_and_adds_entry_points() {
    for surface in [Surface::Nexus, Surface::Studio] {
        let router = app(Blueprint::Showcase, surface);
        let page = format!("{}{}{}", surface.prefix(), surface.prefix(), surface.page());
        let response = router
            .clone()
            .oneshot(request(&page, Method::GET, true, None, false, ""))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let response = router
            .clone()
            .oneshot(request(
                surface.prefix(),
                Method::GET,
                true,
                None,
                false,
                "",
            ))
            .await
            .unwrap();
        let body = to_bytes(response.into_body(), 65536).await.unwrap();
        let html = String::from_utf8(body.to_vec()).unwrap();
        assert!(html.contains("Native panel"));
        assert!(!html.contains("position:fixed"));
        assert!(!html.contains("Open Nexus AI assistant"));
    }
    let response = app(Blueprint::Showcase, Surface::Nexus)
        .oneshot(request(
            "/nexus/chat/query",
            Method::POST,
            true,
            None,
            false,
            "message=Hello",
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[test]
fn browser_boundary_requires_custom_header_and_rejects_cross_site_fetch() {
    let mut req = request(
        "/",
        Method::POST,
        true,
        Some("https://example.test"),
        true,
        "",
    );
    assert!(browser_request(&req));
    req.headers_mut()
        .insert("sec-fetch-site", "cross-site".parse().unwrap());
    assert!(!browser_request(&req));
    req.headers_mut().remove("x-rullst-ai");
    assert!(!browser_request(&req));
}

#[test]
fn htmx_navigation_keeps_styles_and_initializes_the_chat() {
    let html = page(
        AdminAi {
            blueprint: Blueprint::Portfolio,
            surface: Surface::Nexus,
        },
        true,
        "test-csrf-token",
    );
    assert!(!html.contains("<html"));
    assert!(!html.contains("<body"));
    assert!(html.starts_with("<style>"));
    assert!(html.contains("/nexus/copilot.js"));
    assert!(html.contains("id=\"rullst-admin-ai\""));
    assert!(html.contains("value=\"test-csrf-token\""));
}

#[test]
fn language_contract_is_single_language_and_ui_is_english_only() {
    let prompt = system_prompt(AdminAi {
        blueprint: Blueprint::Lms,
        surface: Surface::Studio,
    });
    assert!(prompt.contains("Reply only in the language predominantly used"));
    assert!(prompt.contains("Never repeat the answer in a second language"));
    let html = page(
        AdminAi {
            blueprint: Blueprint::Lms,
            surface: Surface::Studio,
        },
        false,
        "test-csrf-token",
    );
    for unwanted in ["Portuguese", "Voltar", "Enviar", "Sua pergunta", "Olá"] {
        assert!(
            !html.contains(unwanted),
            "unexpected bilingual UI text: {unwanted}"
        );
    }
}
