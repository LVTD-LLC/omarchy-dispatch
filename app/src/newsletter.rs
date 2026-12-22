//! Weekly email signup and confirmation on our own pages. Listmonk stores the
//! subscriber and sends the double opt-in email; readers never see its screens.
//! Its proxy redirects confirmation links in that email to [`CONFIRM_PATH`].

use crate::views::{self, Page};
use crate::{SharedState, routes::html};
use axum::Router;
use axum::extract::{Form, Path, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::get;
use maud::Markup;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};
use uuid::Uuid;

const LISTMONK: &str = "https://omarchy-dispatch-listmonk.cr.lvtd.dev";
const LIST: &str = "48ec43bf-2850-4436-aac6-3ca925faeac9";
/// Identifies a subscriber in its URL, so this page loads no analytics or error scripts.
pub const CONFIRM_PATH: &str = "/newsletter/confirm";

static HTTP: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .expect("static HTTP client settings are valid")
});

/// Ten signups an hour per address. In memory: production runs one web replica.
static ATTEMPTS: LazyLock<Mutex<HashMap<String, (Instant, u32)>>> = LazyLock::new(Mutex::default);

fn allowed(attempts: &mut HashMap<String, (Instant, u32)>, ip: &str, now: Instant) -> bool {
    const WINDOW: Duration = Duration::from_secs(3600);
    if attempts.len() >= 10_000 {
        attempts.retain(|_, (start, _)| now.duration_since(*start) < WINDOW);
        if attempts.len() >= 10_000 {
            return false;
        }
    }
    let entry = attempts.entry(ip.to_owned()).or_insert((now, 0));
    if now.duration_since(entry.0) >= WINDOW {
        *entry = (now, 0);
    }
    entry.1 += 1;
    entry.1 <= 10
}

#[derive(Deserialize)]
struct Signup {
    #[serde(default)]
    email: String,
    /// Hidden from people; bots fill it in.
    #[serde(default)]
    website: String,
}

pub fn routes(router: Router<SharedState>) -> Router<SharedState> {
    router
        .route("/newsletter", get(form).post(subscribe))
        .route("/newsletter/check-inbox", get(check_inbox))
        .route("/newsletter/confirm/{subscriber}", get(confirm_page).post(confirm))
        .route("/newsletter/confirmed", get(confirmed))
}

fn page(state: &SharedState, status: StatusCode, title: &str, path: &str, body: Markup) -> Response {
    html(status, views::layout(state, Page { title, path, user: None, body }))
}

fn form_page(state: &SharedState, status: StatusCode, email: &str, error: Option<&str>) -> Response {
    page(state, status, "Get the weekly dispatch", "/newsletter", views::newsletter::form(email, error))
}

async fn form(State(state): State<SharedState>) -> Response {
    form_page(&state, StatusCode::OK, "", None)
}

fn valid(email: &str) -> bool {
    email.len() <= 254
        && !email.chars().any(|c| c.is_whitespace() || c.is_control())
        && email.split_once('@').is_some_and(|(local, domain)| {
            (1..=64).contains(&local.len())
                && !domain.contains('@')
                && domain.contains('.')
                && domain.split('.').all(|label| !label.is_empty())
        })
}

async fn subscribe(State(state): State<SharedState>, headers: HeaderMap, Form(input): Form<Signup>) -> Response {
    let done = || Redirect::to("/newsletter/check-inbox").into_response();
    if !input.website.is_empty() {
        return done();
    }
    let email = input.email.trim();
    if !valid(email) {
        return form_page(&state, StatusCode::UNPROCESSABLE_ENTITY, email, Some("Enter a valid email address."));
    }
    // CapRover's proxy overwrites X-Real-IP, so visitors cannot choose it.
    let ip = headers.get("x-real-ip").and_then(|v| v.to_str().ok()).unwrap_or("unknown");
    if !allowed(&mut ATTEMPTS.lock().unwrap_or_else(|e| e.into_inner()), ip, Instant::now()) {
        let error = Some("Too many attempts. Try again in an hour.");
        let mut response = form_page(&state, StatusCode::TOO_MANY_REQUESTS, email, error);
        response.headers_mut().insert(header::RETRY_AFTER, header::HeaderValue::from_static("3600"));
        return response;
    }
    if request_opt_in(LISTMONK, email).await {
        return done();
    }
    // Never log the address or the provider's reply.
    tracing::warn!("newsletter signup provider unavailable");
    let error = Some("We couldn't sign you up just now. Try again in a few minutes.");
    form_page(&state, StatusCode::SERVICE_UNAVAILABLE, email, error)
}

/// Listmonk gives the same answer for new and existing addresses, and so do we.
async fn request_opt_in(base: &str, email: &str) -> bool {
    let body = serde_json::json!({"email": email, "name": "", "list_uuids": [LIST]});
    let sent = HTTP
        .post(format!("{base}/api/public/subscription"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(body.to_string())
        .send()
        .await;
    matches!(sent, Ok(response) if response.status().is_success())
}

/// Listmonk's own confirmation form, submitted for the reader.
async fn accept_opt_in(base: &str, subscriber: Uuid) -> bool {
    let url = format!("{base}/subscription/optin/{subscriber}");
    let sent = HTTP.post(url).form(&[("l", LIST), ("confirm", "true")]).send().await;
    matches!(sent, Ok(response) if response.status().is_success())
}

async fn check_inbox(State(state): State<SharedState>) -> Response {
    page(&state, StatusCode::OK, "Check your inbox", "/newsletter/check-inbox", views::newsletter::check_inbox())
}

/// Ask for a click: mail scanners open links, and opening one must not subscribe anybody.
async fn confirm_page(State(state): State<SharedState>, Path(subscriber): Path<Uuid>) -> Response {
    let body = views::newsletter::confirm(subscriber, None);
    page(&state, StatusCode::OK, "Confirm your subscription", CONFIRM_PATH, body)
}

async fn confirm(State(state): State<SharedState>, Path(subscriber): Path<Uuid>) -> Response {
    if accept_opt_in(LISTMONK, subscriber).await {
        return Redirect::to("/newsletter/confirmed").into_response();
    }
    tracing::warn!("newsletter confirmation failed");
    let body = views::newsletter::confirm(subscriber, Some("That didn't work. Try again, or sign up once more."));
    page(&state, StatusCode::SERVICE_UNAVAILABLE, "Confirm your subscription", CONFIRM_PATH, body)
}

async fn confirmed(State(state): State<SharedState>) -> Response {
    page(&state, StatusCode::OK, "You're subscribed", "/newsletter/confirmed", views::newsletter::confirmed())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::routing::post;

    #[test]
    fn addresses_and_limits() {
        for good in ["a@b.co", "first.last+tag@mail.example.com"] {
            assert!(valid(good), "{good}");
        }
        for bad in ["", "a", "a@b", "@b.co", "a@b@c.co", "a b@c.co", "a@.co", "a@b.co\n"] {
            assert!(!valid(bad), "{bad:?}");
        }
        let (mut attempts, now) = (HashMap::new(), Instant::now());
        assert!((0..10).all(|_| allowed(&mut attempts, "a", now)));
        assert!(!allowed(&mut attempts, "a", now) && allowed(&mut attempts, "b", now));
        assert!(allowed(&mut attempts, "a", now + Duration::from_secs(3600)));
    }

    #[tokio::test]
    async fn listmonk_requests() {
        let app = Router::new()
            .route(
                "/api/public/subscription",
                post(|body: String| async move {
                    let v: serde_json::Value = serde_json::from_str(&body).unwrap();
                    assert_eq!(v["list_uuids"][0], LIST);
                    if v["email"] == "a@b.co" { StatusCode::OK } else { StatusCode::INTERNAL_SERVER_ERROR }
                }),
            )
            .route(
                "/subscription/optin/{id}",
                post(|Path(id): Path<Uuid>, body: String| async move {
                    assert_eq!(body, format!("l={LIST}&confirm=true"));
                    if id.is_nil() { StatusCode::NOT_FOUND } else { StatusCode::OK }
                }),
            );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        assert!(request_opt_in(&base, "a@b.co").await && !request_opt_in(&base, "down@b.co").await);
        assert!(accept_opt_in(&base, Uuid::from_u128(1)).await && !accept_opt_in(&base, Uuid::nil()).await);
        assert!(!request_opt_in("http://127.0.0.1:1", "a@b.co").await);
    }
}
