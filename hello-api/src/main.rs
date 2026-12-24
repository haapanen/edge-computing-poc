use std::{env, error::Error, net::SocketAddr, time::Duration};

use axum::{Json, Router, routing::get};
use axum_server::{Handle, tls_rustls::RustlsConfig};
use serde::Serialize;
use tokio::signal::unix::{SignalKind, signal};

const SHUTDOWN_GRACE_PERIOD: Duration = Duration::from_secs(10);

#[derive(Serialize)]
struct Hello {
    message: &'static str,
}

async fn hello() -> Json<Hello> {
    Json(Hello {
        message: "Hello, world!",
    })
}

fn app() -> Router {
    Router::new()
        .route("/", get(hello))
        .route("/healthz", get(|| async { "ok" }))
}

fn env_or(name: &str, default: &str) -> String {
    env::var(name).unwrap_or_else(|_| default.to_owned())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let addr: SocketAddr = env_or("LISTEN_ADDR", "0.0.0.0:8443").parse()?;
    let cert_path = env_or("TLS_CERT_PATH", "certs/tls.crt");
    let key_path = env_or("TLS_KEY_PATH", "certs/tls.key");

    let tls = RustlsConfig::from_pem_file(&cert_path, &key_path)
        .await
        .map_err(|e| format!("failed to load TLS files {cert_path} and {key_path}: {e}"))?;

    let mut sigterm = signal(SignalKind::terminate())?;
    let mut sigint = signal(SignalKind::interrupt())?;
    let handle = Handle::new();
    tokio::spawn({
        let handle = handle.clone();
        async move {
            tokio::select! {
                _ = sigterm.recv() => {}
                _ = sigint.recv() => {}
            }
            println!("shutting down");
            handle.graceful_shutdown(Some(SHUTDOWN_GRACE_PERIOD));
        }
    });

    println!("listening on https://{addr}");
    axum_server::bind_rustls(addr, tls)
        .handle(handle)
        .serve(app().into_make_service())
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use axum::{
        body::Body,
        http::{Request, StatusCode, header::CONTENT_TYPE},
    };
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    use super::*;

    async fn get_path(path: &str) -> axum::response::Response {
        let request = Request::get(path).body(Body::empty()).unwrap();
        app().oneshot(request).await.unwrap()
    }

    #[tokio::test]
    async fn root_returns_hello_json() {
        let response = get_path("/").await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[CONTENT_TYPE], "application/json");
        let body = response.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(body, r#"{"message":"Hello, world!"}"#);
    }

    #[tokio::test]
    async fn healthz_is_ok() {
        assert_eq!(get_path("/healthz").await.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn unknown_path_is_not_found() {
        assert_eq!(get_path("/nope").await.status(), StatusCode::NOT_FOUND);
    }
}
