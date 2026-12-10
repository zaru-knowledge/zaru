// SPDX-License-Identifier: AGPL-3.0-only

//! HTTP behaviour of the skeleton's routers (E0.4).

use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use axum::routing::get;
use tower::ServiceExt;
use zaru_service::metrics::Metrics;
use zaru_service::{HEALTH_BODY, METRICS_CONTENT_TYPE, admin_router, public_router};

async fn call(router: &Router, path: &str) -> (StatusCode, Option<String>, String) {
    let response = router
        .clone()
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .map(|v| v.to_str().unwrap().to_owned());
    let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
    (
        status,
        content_type,
        String::from_utf8(body.to_vec()).unwrap(),
    )
}

fn service_routes() -> Router {
    Router::new().route("/v1/items/{id}", get(|| async { "item" }))
}

#[tokio::test]
async fn public_healthz() {
    let metrics = Arc::new(Metrics::default());
    let public = public_router(Router::new(), metrics);
    let (status, ct, body) = call(&public, "/healthz").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ct.as_deref(), Some("text/plain; charset=utf-8"));
    assert_eq!(body, HEALTH_BODY);
}

#[tokio::test]
async fn admin_healthz_and_metrics() {
    let metrics = Arc::new(Metrics::default());
    let admin = admin_router(metrics);
    let admin = admin.router();
    let (status, _, body) = call(admin, "/healthz").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, HEALTH_BODY);
    let (status, ct, body) = call(admin, "/metrics").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ct.as_deref(), Some(METRICS_CONTENT_TYPE));
    assert!(body.contains("# TYPE zaru_http_requests_total counter"));
    assert!(body.contains("zaru_log_events_dropped_total 0"));
}

#[tokio::test]
async fn metrics_are_not_on_the_public_listener() {
    let metrics = Arc::new(Metrics::default());
    let public = public_router(service_routes(), metrics);
    let (status, _, body) = call(&public, "/metrics").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body.is_empty());
}

#[tokio::test]
async fn requests_are_counted_by_route_template_never_by_path() {
    let metrics = Arc::new(Metrics::default());
    let public = public_router(service_routes(), metrics.clone());
    let admin = admin_router(metrics);

    let (status, _, _) = call(&public, "/v1/items/alice-secret-id").await;
    assert_eq!(status, StatusCode::OK);
    call(&public, "/v1/items/bob").await;
    call(&public, "/healthz").await;
    let (status, _, _) = call(&public, "/no/such/path/carol").await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (_, _, text) = call(admin.router(), "/metrics").await;
    assert!(
        text.contains("zaru_http_requests_total{route=\"/v1/items/{id}\",status_class=\"2xx\"} 2")
    );
    assert!(text.contains("zaru_http_requests_total{route=\"/healthz\",status_class=\"2xx\"} 1"));
    assert!(text.contains("zaru_http_requests_total{route=\"unmatched\",status_class=\"4xx\"} 1"));
    for leaked in ["alice", "bob", "carol", "/no/such"] {
        assert!(
            !text.contains(leaked),
            "metrics leak the request path: {leaked}"
        );
    }
}

#[tokio::test]
async fn each_request_is_counted_once() {
    let metrics = Arc::new(Metrics::default());
    let public = public_router(service_routes(), metrics.clone());
    let admin = admin_router(metrics);
    call(&public, "/healthz").await;
    call(&public, "/nowhere").await;
    let (_, _, text) = call(admin.router(), "/metrics").await;
    let total: u64 = text
        .lines()
        .filter(|l| l.starts_with("zaru_http_requests_total{"))
        .map(|l| l.rsplit(' ').next().unwrap().parse::<u64>().unwrap())
        .sum();
    assert_eq!(total, 2);
}

#[tokio::test]
async fn headers_with_a_client_address_never_reach_the_service() {
    // Review of fix 1: a service could read a forwarding header and store
    // the client address. The public router removes them first.
    use axum::http::HeaderMap;
    let seen = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let seen2 = seen.clone();
    let routes = Router::new().route(
        "/echo",
        get(move |headers: HeaderMap| {
            let seen = seen2.clone();
            async move {
                let mut names: Vec<String> =
                    headers.keys().map(|k| k.as_str().to_owned()).collect();
                seen.lock().unwrap().append(&mut names);
                "ok"
            }
        }),
    );
    let public = public_router(routes, Arc::new(Metrics::default()));
    let mut req = Request::get("/echo").body(Body::empty()).unwrap();
    for (name, value) in [
        ("x-forwarded-for", "203.0.113.7"),
        ("X-Forwarded-Host", "a"),
        ("x-original-forwarded-for", "203.0.113.8"),
        ("forwarded", "for=192.0.2.1"),
        ("x-real-ip", "192.0.2.2"),
        ("cf-connecting-ip", "192.0.2.3"),
        ("true-client-ip", "192.0.2.4"),
        ("x-envoy-external-address", "192.0.2.5"),
        ("via", "1.1 proxy"),
        ("accept", "text/plain"),
    ] {
        req.headers_mut().insert(
            axum::http::HeaderName::from_bytes(name.as_bytes()).unwrap(),
            value.parse().unwrap(),
        );
    }
    let response = public.oneshot(req).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(*seen.lock().unwrap(), ["accept"]);
}
