//! 追踪 `POST /greet`：先找到 `app` 的路由，再看 `Json<GreetRequest>`，
//! 最后看 `greet` 中的校验。试对比 `{"name":42}` 和 `{"name":" "}`：
//! 只有后者能进入函数体。`cargo test greet_route` 不需要占用网络端口。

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
    use axum::{
        body::{Body, to_bytes},
        http::Request,
        response::Response,
    };
    use tower::ServiceExt;

    async fn post_greet(content_type: &str, body: Body) -> Response {
        let request = Request::post("/greet")
            .header("content-type", content_type)
            .body(body)
            .unwrap();
        app().oneshot(request).await.unwrap()
    }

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
        let response = post_greet("application/json", Body::from(r#"{"name":" Rust "}"#)).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()["content-type"], "application/json");
        assert_eq!(
            to_bytes(response.into_body(), 1024).await.unwrap(),
            r#"{"message":"Hello, Rust!"}"#
        );
    }

    #[tokio::test]
    async fn greet_route_rejects_blank_names() {
        let response = post_greet("application/json", Body::from(r#"{"name":"  "}"#)).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(response.headers()["content-type"], "application/json");
    }

    #[tokio::test]
    async fn greet_route_checks_character_limit() {
        for (length, expected) in [(100, StatusCode::OK), (101, StatusCode::BAD_REQUEST)] {
            let body = format!(r#"{{"name":"{}"}}"#, "学".repeat(length));
            let response = post_greet("application/json", Body::from(body)).await;
            assert_eq!(response.status(), expected);
        }
    }

    #[tokio::test]
    async fn greet_route_rejects_invalid_json() {
        let response = post_greet("application/json", Body::from("{")).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(
            response.headers()["content-type"],
            "text/plain; charset=utf-8"
        );
    }

    #[tokio::test]
    async fn greet_route_rejects_wrong_media_type_or_shape_before_validation() {
        for (content_type, body, expected) in [
            (
                "text/plain",
                r#"{"name":"Rust"}"#,
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
            ),
            ("application/json", "{}", StatusCode::UNPROCESSABLE_ENTITY),
            (
                "application/json",
                r#"{"name":42}"#,
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
        ] {
            let response = post_greet(content_type, Body::from(body)).await;
            assert_eq!(response.status(), expected, "{content_type}: {body}");
        }
    }
}
