//! Verifies that requests are executed through a `reqwest-middleware` client.

#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "reqwest-middleware", not(feature = "blocking")))]

use axum::{
    Json, Router,
    http::{Extensions, HeaderMap, HeaderValue, StatusCode},
    routing::get,
};
use reqwest::{Request, Response};
use reqwest_middleware::{ClientBuilder, Middleware, Next};
use resend_rs::{Config, Method, Resend};

struct AddTraceHeader;

#[async_trait::async_trait]
impl Middleware for AddTraceHeader {
    async fn handle(
        &self,
        mut request: Request,
        extensions: &mut Extensions,
        next: Next<'_>,
    ) -> reqwest_middleware::Result<Response> {
        drop(
            request
                .headers_mut()
                .insert("x-trace-id", HeaderValue::from_static("trace-123")),
        );
        next.run(request, extensions).await
    }
}

async fn ping(headers: HeaderMap) -> (StatusCode, Json<serde_json::Value>) {
    if headers.get("x-trace-id") == Some(&HeaderValue::from_static("trace-123"))
        && headers.get("x-init") == Some(&HeaderValue::from_static("from-init"))
    {
        (StatusCode::OK, Json(serde_json::json!({ "ok": true })))
    } else {
        (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false })),
        )
    }
}

#[tokio::test]
async fn middleware_client_runs_middleware() {
    let app = Router::new().route("/ping", get(ping));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    let client = ClientBuilder::new(reqwest::Client::new())
        .with_init(|request: reqwest_middleware::RequestBuilder| {
            request.header("x-init", "from-init")
        })
        .with(AddTraceHeader)
        .build();
    let resend = Resend::with_config(
        Config::builder("re_test")
            .base_url(format!("http://{addr}").parse().unwrap())
            .rate_limit(None)
            .middleware_client(client)
            .build(),
    );

    let response = resend
        .send_raw(Method::GET, "/ping", None::<()>, None::<()>, None)
        .await
        .unwrap();

    assert_eq!(response, serde_json::json!({ "ok": true }));

    server.abort();
}
