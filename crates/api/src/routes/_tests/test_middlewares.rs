use super::*;
use axum::routing::get;
use tower::ServiceExt;

/// Sent without `ConnectInfo`: the rate limiter, when present, cannot find the peer
/// address it keys on and refuses the request, so a `200` proves it is absent.
async fn status_without_peer_address(config: &Config) -> StatusCode {
    let app = with_middlewares(Router::new().route("/", get(|| async { "ok" })), config);
    let request = Request::get("/")
        .body(Body::empty())
        .expect("building the request");
    app.oneshot(request)
        .await
        .expect("routing the request")
        .status()
}

#[tokio::test]
async fn test_rate_limiter_is_on_by_default() {
    let config = config::testing::test_config();

    let status = status_without_peer_address(&config).await;

    assert_ne!(
        status,
        StatusCode::OK,
        "the rate limiter must refuse a request it cannot key, got {status}"
    );
}

#[tokio::test]
async fn test_zero_burst_size_switches_the_rate_limiter_off() {
    let mut config = config::testing::test_config();
    config.api.rate_limiter_burst_size = 0;

    let status = status_without_peer_address(&config).await;

    assert_eq!(
        status,
        StatusCode::OK,
        "a burst size of 0 must not add the rate limiter, got {status}"
    );
}

#[tokio::test]
async fn test_zero_refresh_period_switches_the_rate_limiter_off() {
    let mut config = config::testing::test_config();
    config.api.rate_limiter_refresh_per_second = 0;

    let status = status_without_peer_address(&config).await;

    assert_eq!(
        status,
        StatusCode::OK,
        "a refresh period of 0 must not add the rate limiter, got {status}"
    );
}
