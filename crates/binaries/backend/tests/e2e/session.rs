use reqwest::header::{COOKIE, LOCATION, SET_COOKIE};
use reqwest::redirect::Policy;
use serde_json::Value;
use uuid::Uuid;

use crate::backend::Backend;

const USERNAME: &str = "oidcuser";
const PASSWORD: &str = "oidcpass";

/// A logged in browser: the backend's httpOnly cookies live in the client's cookie jar.
pub struct Session {
    pub client: reqwest::Client,
    pub user_id: Uuid,
}

pub fn anonymous() -> reqwest::Client {
    reqwest::Client::builder()
        .redirect(Policy::none())
        .build()
        .expect("failed to build the http client")
}

/// Logs in through the real flow: the backend's login redirect, Keycloak's login form, then the
/// backend's callback.
pub async fn login(backend: &Backend) -> Session {
    let client = reqwest::Client::builder()
        .redirect(Policy::none())
        .cookie_store(true)
        .build()
        .expect("failed to build the http client");

    let started = client
        .get(backend.url("/api/auth/login"))
        .send()
        .await
        .expect("the login request failed");
    let authorize_url = header(&started, LOCATION.as_str());

    let callback = submit_login_form(&authorize_url).await;
    let finished = client
        .get(backend.url(&format!("/api/auth/callback?{callback}")))
        .send()
        .await
        .expect("the callback request failed");
    assert!(
        finished.status().is_redirection(),
        "the callback should redirect to the frontend, got {}",
        finished.status()
    );

    let me: Value = client
        .get(backend.url("/api/auth/me"))
        .send()
        .await
        .expect("the me request failed")
        .json()
        .await
        .expect("the me answer was not JSON");
    let user_id = me["id"]
        .as_str()
        .and_then(|id| id.parse().ok())
        .unwrap_or_else(|| panic!("no user id in the me answer: {me}"));

    Session { client, user_id }
}

/// Keycloak marks its login cookies `Secure`, so a cookie store drops them over plain HTTP: the
/// cookies are echoed back by hand.
async fn submit_login_form(authorize_url: &str) -> String {
    let client = reqwest::Client::builder()
        .redirect(Policy::none())
        .build()
        .expect("failed to build the login client");

    let page = client
        .get(authorize_url)
        .send()
        .await
        .expect("the authorize request failed");
    let cookies = page
        .headers()
        .get_all(SET_COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .filter_map(|cookie| cookie.split(';').next())
        .collect::<Vec<_>>()
        .join("; ");
    let html = page.text().await.expect("the login page was not text");

    let submitted = client
        .post(form_action(&html))
        .header(COOKIE, cookies)
        .form(&[
            ("username", USERNAME),
            ("password", PASSWORD),
            ("credentialId", ""),
        ])
        .send()
        .await
        .expect("the login form submission failed");
    let location = header(&submitted, LOCATION.as_str());

    location
        .split_once('?')
        .unwrap_or_else(|| panic!("no query string in the callback url: {location}"))
        .1
        .to_owned()
}

fn header(response: &reqwest::Response, name: &str) -> String {
    response
        .headers()
        .get(name)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_else(|| panic!("no {name} header, status {}", response.status()))
        .to_owned()
}

fn form_action(html: &str) -> String {
    let tag = html
        .split('<')
        .find(|tag| tag.starts_with("form") && tag.contains("kc-form-login"))
        .unwrap_or_else(|| {
            panic!(
                "no login form in the page: {}",
                &html[..html.len().min(300)]
            )
        });
    tag.split_once("action=\"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(action, _)| action.replace("&amp;", "&"))
        .unwrap_or_else(|| panic!("the login form has no action: {tag}"))
}
