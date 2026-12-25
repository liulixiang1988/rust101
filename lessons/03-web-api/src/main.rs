use axum::{
    Json, Router,
    http::StatusCode,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct GreetRequest {
    name: String,
}

#[derive(Serialize)]
struct Message {
    message: String,
}

async fn health() -> &'static str {
    "ok"
}

async fn greet(Json(request): Json<GreetRequest>) -> (StatusCode, Json<Message>) {
    let name = request.name.trim();
    if name.is_empty() || name.chars().count() > 100 {
        return (
            StatusCode::BAD_REQUEST,
            Json(Message {
                message: "name must contain 1 to 100 characters".to_owned(),
            }),
        );
    }

    (
        StatusCode::OK,
        Json(Message {
            message: format!("Hello, {name}!"),
        }),
    )
}

fn app() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/greet", post(greet))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("Listening on http://127.0.0.1:3000");
    axum::serve(listener, app()).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, body::to_bytes, http::Request};
    use tower::ServiceExt;

    #[tokio::test]
    async fn health_route_returns_ok() {
        let response = app()
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(to_bytes(response.into_body(), 1024).await.unwrap(), "ok");
    }

    #[tokio::test]
    async fn greet_route_returns_json() {
        let response = app()
            .oneshot(
                Request::post("/greet")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"name":" Rust "}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()["content-type"], "application/json");
        assert_eq!(
            to_bytes(response.into_body(), 1024).await.unwrap(),
            r#"{"message":"Hello, Rust!"}"#
        );
    }

    #[tokio::test]
    async fn greet_route_rejects_blank_names() {
        let response = app()
            .oneshot(
                Request::post("/greet")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"name":"  "}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn greet_route_checks_character_limit() {
        for (length, expected) in [(100, StatusCode::OK), (101, StatusCode::BAD_REQUEST)] {
            let body = format!(r#"{{"name":"{}"}}"#, "学".repeat(length));
            let response = app()
                .oneshot(
                    Request::post("/greet")
                        .header("content-type", "application/json")
                        .body(Body::from(body))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), expected);
        }
    }

    #[tokio::test]
    async fn greet_route_rejects_invalid_json() {
        let response = app()
            .oneshot(
                Request::post("/greet")
                    .header("content-type", "application/json")
                    .body(Body::from("{"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }
}
