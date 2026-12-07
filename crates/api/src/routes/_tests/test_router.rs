use super::*;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use config::SwaggerConfig;
use tower::ServiceExt;

const OPENAPI_PATH: &str = "/test/openapi.json";

async fn openapi_status(config: &Config) -> StatusCode {
    let routes: Router = with_swagger(Router::new(), config);
    let request = Request::get(OPENAPI_PATH)
        .body(Body::empty())
        .expect("building the request");
    routes
        .oneshot(request)
        .await
        .expect("routing the request")
        .status()
}

#[tokio::test]
async fn test_with_swagger_mounts_nothing_when_disabled() {
    let config = config::testing::test_config();

    let status = openapi_status(&config).await;

    assert_eq!(
        status,
        StatusCode::NOT_FOUND,
        "the OpenAPI document must not be served without swagger, got {status}"
    );
}

#[tokio::test]
async fn test_with_swagger_serves_the_openapi_document_when_enabled() {
    let mut config = config::testing::test_config();
    config.swagger = Some(SwaggerConfig {
        swagger_ui_path: "/test/swagger-ui".to_string(),
        openapi_path: OPENAPI_PATH.to_string(),
    });

    let status = openapi_status(&config).await;

    assert_eq!(
        status,
        StatusCode::OK,
        "the OpenAPI document must be served at {OPENAPI_PATH}, got {status}"
    );
}
