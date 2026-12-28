// SPDX-License-Identifier: MIT OR Apache-2.0
//! The browser front end of ConfigurAnt: the wizard of `configurant::wizard`, served as plain HTML pages on
//! loopback by HTTPAnt, for one visitor and one run. Design and the reasons for every rule below:
//! `docs/BROWSER-WIZARD.md`.
//!
//! The pages decide nothing. Every question, its order, its validation, the secrets rule and the review come from
//! the library's `Wizard`; a form post becomes the same events a terminal or a window sends. Nothing is written
//! until the person has read the review and pressed the button, and then the file is written the way the other
//! front ends write it: `<file>.bak` first (refused if it exists), then the file.
//!
//! What a page on loopback must still defend against (any program, and any web page open in the person's
//! browser, can send requests to `127.0.0.1`):
//!
//! - the server binds `127.0.0.1` on a port the system picks, never anything else;
//! - the launch address carries a one-time token; the first visit swaps it for a random session path
//!   (`/s/<session>/`), and every other route lives under that path, so a request without it is refused;
//! - a `Host` other than `127.0.0.1:PORT` or `localhost:PORT` is refused (DNS rebinding);
//! - a `POST` whose `Origin` is not this server is refused (cross-site forms);
//! - every response says: no script, no outside resource, no framing, no cache, no referrer;
//! - there is no cookie at all: a cookie is scoped by host, not port, and would reach any other local server the
//!   browser visits (see "Known limit" in the design note); the session path is sent only to this port;
//! - a secret has no text box, is never in a page, and a hand-made post for one is refused.
//!
//! The binary or program that starts this prints the launch address; it does not open a browser.
//!
//! ```no_run
//! use configurant::{Loader, Needs, Schema};
//! use configurant_web::{Outcome, Setup, Web};
//!
//! # async fn run() -> Result<(), configurant_web::WebError> {
//! let web = Web::start(|| {
//!     let schema = Schema::parse(r#"
//! project = { name = "demo", version = "1", summary = "demo", schema_version = 1 }
//! value = [{ key = "port", type = "int", default = 8080, description = "listen port" }]
//! "#).unwrap();
//!     let config = Loader::new(&schema).build().unwrap();
//!     Setup { config, modules: None, needs: Needs::default(), file: "demo.toml".into() }
//! })
//! .await?;
//! println!("Open this address in your browser: {}", web.launch_url());
//! match web.finished().await? {
//!     Outcome::Written(path) => println!("saved {}", path.display()),
//!     other => println!("not saved: {other:?}"),
//! }
//! # Ok(())
//! # }
//! ```
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod actor;
mod guard;
mod page;

use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use configurant::view::Event;
use httpant::http::header::{CONTENT_TYPE, LOCATION};
use httpant::http::{Method, StatusCode};
use httpant::{Body, IntoResponse, PathParams, Request, Response, RunningServer, Server};
use tokio::sync::oneshot;

pub use actor::Setup;
use actor::{Action, Msg, Snapshot, Submit};

/// A text box post is small; anything bigger is not from our page.
const MAX_POST: usize = 64 * 1024;

/// How the run ended.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Outcome {
    /// The person confirmed and the file was written (or created).
    Written(PathBuf),
    /// The person confirmed and the file could not be written; the reason is the text.
    Failed(String),
    /// Nobody confirmed: the wizard sat idle for longer than the idle timeout.
    Abandoned,
}

/// Why the wizard could not start.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum WebError {
    /// The loopback listener could not be set up.
    #[error("cannot listen on 127.0.0.1: {0}")]
    Bind(String),
    /// Random bytes for the launch token or session path could not be had.
    #[error("cannot make a launch token: {0}")]
    Token(String),
    /// The HTTP server failed.
    #[error("the web server failed: {0}")]
    Server(String),
}

struct Shared {
    port: u16,
    /// The one-time token in the launch address; `None` once it has been swapped for the session path.
    launch: Mutex<Option<String>>,
    /// The random path segment that proves a request comes from the browser that used the launch address.
    session: String,
    tx: mpsc::Sender<Msg>,
    /// A refusal to show on the next page load, once.
    flash: Mutex<Option<String>>,
    last: Mutex<Instant>,
}

/// A running wizard server. Print [`Web::launch_url`], then [`Web::finished`] waits for the end.
pub struct Web {
    server: RunningServer,
    launch_url: String,
    done: oneshot::Receiver<Outcome>,
    shared: Arc<Shared>,
    idle: Duration,
}

impl Web {
    /// Start the wizard. `build` runs on the wizard's own thread and returns what to ask about, so the
    /// configuration and the modules never cross threads. Returns once the server is listening.
    pub async fn start(build: impl FnOnce() -> Setup + Send + 'static) -> Result<Web, WebError> {
        let listener = std::net::TcpListener::bind("127.0.0.1:0")
            .map_err(|e| WebError::Bind(e.to_string()))?;
        let port = listener
            .local_addr()
            .map_err(|e| WebError::Bind(e.to_string()))?
            .port();
        let token = guard::random_token().map_err(|e| WebError::Token(e.to_string()))?;
        let session = guard::random_token().map_err(|e| WebError::Token(e.to_string()))?;
        let (tx, rx) = mpsc::channel();
        let (done_tx, done) = oneshot::channel();
        std::thread::spawn(move || actor::run(build, rx, done_tx));
        let shared = Arc::new(Shared {
            port,
            launch: Mutex::new(Some(token.clone())),
            session,
            tx,
            flash: Mutex::new(None),
            last: Mutex::new(Instant::now()),
        });
        let (launch, home, event, css) = (
            shared.clone(),
            shared.clone(),
            shared.clone(),
            shared.clone(),
        );
        let (api_view, api_event) = (shared.clone(), shared.clone());
        let server = Server::new()
            .get("/", move |req: Request| {
                let s = launch.clone();
                async move { secure(get_launch(s, req)) }
            })
            .get("/s/:sid/", move |req: Request| {
                let s = home.clone();
                async move { secure(get_home(s, req).await) }
            })
            .post("/s/:sid/event", move |req: Request| {
                let s = event.clone();
                async move { secure(post_event(s, req).await) }
            })
            .get("/s/:sid/api/view", move |req: Request| {
                let s = api_view.clone();
                async move { secure(api_get_view(s, req).await) }
            })
            .post("/s/:sid/api/event", move |req: Request| {
                let s = api_event.clone();
                async move { secure(api_post_event(s, req).await) }
            })
            .get("/s/:sid/style.css", move |req: Request| {
                let s = css.clone();
                async move { secure(get_css(s, req)) }
            })
            .serve(listener)
            .await
            .map_err(|e| WebError::Server(e.to_string()))?;
        Ok(Web {
            server,
            launch_url: format!("http://127.0.0.1:{port}/?t={token}"),
            done,
            shared,
            idle: Duration::from_secs(30 * 60),
        })
    }

    /// The address to open in a browser. It works once: the first visit swaps its token for the session path.
    pub fn launch_url(&self) -> &str {
        &self.launch_url
    }

    /// The address the server listens on (always loopback).
    pub fn addr(&self) -> std::net::SocketAddr {
        self.server.addr()
    }

    /// Stop after this long without a request (default 30 minutes).
    pub fn idle_timeout(mut self, idle: Duration) -> Self {
        self.idle = idle;
        self
    }

    /// Wait until the file is written (or cannot be) or the wizard sits idle, then stop the server.
    pub async fn finished(self) -> Result<Outcome, WebError> {
        let Web {
            server,
            mut done,
            shared,
            idle,
            ..
        } = self;
        let outcome = loop {
            tokio::select! {
                got = &mut done => break got.unwrap_or(Outcome::Abandoned),
                () = tokio::time::sleep(Duration::from_millis(200)) => {
                    let quiet = shared.last.lock().map(|t| t.elapsed()).unwrap_or_default();
                    if quiet >= idle {
                        break Outcome::Abandoned;
                    }
                }
            }
        };
        server
            .shutdown()
            .await
            .map_err(|e| WebError::Server(e.to_string()))?;
        Ok(outcome)
    }
}

/// Add the headers every response carries.
fn secure(mut res: Response) -> Response {
    for (name, value) in guard::security_headers() {
        res.headers_mut().insert(name, value);
    }
    res
}

fn refuse(status: StatusCode, why: &str) -> Response {
    (status, why.to_owned()).into_response()
}

fn touch(s: &Shared) {
    if let Ok(mut last) = s.last.lock() {
        *last = Instant::now();
    }
}

/// The checks every request passes: a known `Host`, and for a post an `Origin` that is this server.
fn check(s: &Shared, req: &Request) -> Option<Response> {
    if !guard::host_ok(req.headers(), s.port) {
        return Some(refuse(
            StatusCode::FORBIDDEN,
            "this server answers only to 127.0.0.1 and localhost",
        ));
    }
    if req.method() == Method::POST && !guard::origin_ok(req.headers(), s.port) {
        return Some(refuse(
            StatusCode::FORBIDDEN,
            "a form post must come from this page",
        ));
    }
    None
}

/// The request is under this run's session path: the `:sid` of the route equals the random segment, compared
/// without stopping at the first difference.
fn has_session(s: &Shared, req: &Request) -> bool {
    req.extensions()
        .get::<PathParams>()
        .and_then(|p| p.get("sid"))
        .is_some_and(|sid| guard::ct_eq(sid, &s.session))
}

fn session_path(s: &Shared) -> String {
    format!("/s/{}/", s.session)
}

fn see_other(to: &str) -> Response {
    let mut res = Response::new(Body::empty());
    *res.status_mut() = StatusCode::SEE_OTHER;
    if let Ok(v) = to.parse() {
        res.headers_mut().insert(LOCATION, v);
    }
    res
}

fn html(text: String) -> Response {
    let mut res = Response::new(Body::from_bytes(text));
    res.headers_mut().insert(
        CONTENT_TYPE,
        httpant::http::HeaderValue::from_static("text/html; charset=utf-8"),
    );
    res
}

fn get_css(s: Arc<Shared>, req: Request) -> Response {
    if let Some(res) = check(&s, &req) {
        return res;
    }
    if !has_session(&s, &req) {
        return refuse(StatusCode::FORBIDDEN, "open the launch address first");
    }
    let mut res = Response::new(Body::from_bytes(page::CSS));
    res.headers_mut().insert(
        CONTENT_TYPE,
        httpant::http::HeaderValue::from_static("text/css; charset=utf-8"),
    );
    res
}

async fn ask(s: &Shared, msg: impl FnOnce(oneshot::Sender<Snapshot>) -> Msg) -> Option<Snapshot> {
    let (tx, rx) = oneshot::channel();
    s.tx.send(msg(tx)).ok()?;
    rx.await.ok()
}

/// `GET /`: only the launch address does anything here. Its one-time token is swapped for the session path, and
/// the person is sent there. No cookie is set: a cookie is not scoped to a port.
fn get_launch(s: Arc<Shared>, req: Request) -> Response {
    if let Some(res) = check(&s, &req) {
        return res;
    }
    touch(&s);
    let query = req.uri().query().unwrap_or("");
    let Some((_, token)) = guard::form_pairs(query).into_iter().find(|(k, _)| k == "t") else {
        return refuse(
            StatusCode::FORBIDDEN,
            "open the launch address that the program printed",
        );
    };
    let ok = s
        .launch
        .lock()
        .ok()
        .and_then(|mut slot| match slot.as_deref() {
            Some(expected) if guard::ct_eq(expected, &token) => slot.take(),
            _ => None,
        })
        .is_some();
    if !ok {
        return refuse(
            StatusCode::FORBIDDEN,
            "this launch address was used already or is wrong; start the wizard again",
        );
    }
    see_other(&session_path(&s))
}

async fn get_home(s: Arc<Shared>, req: Request) -> Response {
    if let Some(res) = check(&s, &req) {
        return res;
    }
    touch(&s);
    if !has_session(&s, &req) {
        return refuse(
            StatusCode::FORBIDDEN,
            "open the launch address that the program printed",
        );
    }
    let Some(mut snap) = ask(&s, Msg::Page).await else {
        return refuse(StatusCode::SERVICE_UNAVAILABLE, "the wizard has stopped");
    };
    if let Some(error) = s.flash.lock().ok().and_then(|mut f| f.take()) {
        snap.refused = Some(configurant::view::Refusal {
            key: String::new(),
            error,
        });
    }
    html(page::render(&snap))
}

async fn post_event(s: Arc<Shared>, req: Request) -> Response {
    if let Some(res) = check(&s, &req) {
        return res;
    }
    if !has_session(&s, &req) {
        return refuse(StatusCode::FORBIDDEN, "open the launch address first");
    }
    touch(&s);
    let body = match req.into_body().text(MAX_POST).await {
        Ok(text) => text,
        Err(_) => {
            return refuse(StatusCode::PAYLOAD_TOO_LARGE, "that form post is too large");
        }
    };
    let mut fields = Vec::new();
    let mut action = None;
    for (name, text) in guard::form_pairs(&body) {
        if let Some(key) = name.strip_prefix("v.") {
            fields.push((key.to_owned(), text));
        } else if name == "action" {
            action = Some(text);
        }
    }
    let action = match action.as_deref() {
        Some("next") => Action::Next,
        Some("back") => Action::Back,
        Some("confirm") => Action::Confirm,
        Some(other) if other.starts_with("goto:") => {
            Action::Goto(other["goto:".len()..].to_owned())
        }
        _ => {
            return refuse(
                StatusCode::BAD_REQUEST,
                "the action must be one of: next, back, confirm, goto:STEP",
            );
        }
    };
    let Some(snap) = ask(&s, |tx| Msg::Submit(Submit { fields, action }, tx)).await else {
        return refuse(StatusCode::SERVICE_UNAVAILABLE, "the wizard has stopped");
    };
    if snap.finished.is_some() {
        return html(page::render(&snap));
    }
    if let (Some(r), Ok(mut f)) = (&snap.refused, s.flash.lock()) {
        *f = Some(r.error.clone());
    }
    see_other(&session_path(&s))
}

/// What the JSON endpoints answer with: the wizard's view, why the last event changed nothing, and how the end went.
fn json(status: StatusCode, snap: &Snapshot) -> Response {
    let finished = match &snap.finished {
        Some(Ok(path)) => serde_json::json!({ "written": path.display().to_string() }),
        Some(Err(why)) => serde_json::json!({ "failed": why }),
        None => serde_json::Value::Null,
    };
    let body = serde_json::json!({
        "view": snap.view,
        "refused": snap.refused.as_ref().map(|r| serde_json::json!({ "key": r.key, "error": r.error })),
        "finished": finished,
    });
    let mut res = Response::new(Body::from_bytes(body.to_string()));
    *res.status_mut() = status;
    res.headers_mut().insert(
        CONTENT_TYPE,
        httpant::http::HeaderValue::from_static("application/json"),
    );
    res
}

async fn api_get_view(s: Arc<Shared>, req: Request) -> Response {
    if let Some(res) = check(&s, &req) {
        return res;
    }
    if !has_session(&s, &req) {
        return refuse(StatusCode::FORBIDDEN, "open the launch address first");
    }
    touch(&s);
    match ask(&s, Msg::Page).await {
        Some(snap) => json(StatusCode::OK, &snap),
        None => refuse(StatusCode::SERVICE_UNAVAILABLE, "the wizard has stopped"),
    }
}

/// The body is one `Event` as `configurant::view` defines it, e.g. `{"event":"set","key":"port","text":"8080"}`.
/// A refused event answers 422 with the same body shape, so a client reads `refused.error` either way.
async fn api_post_event(s: Arc<Shared>, req: Request) -> Response {
    if let Some(res) = check(&s, &req) {
        return res;
    }
    if !has_session(&s, &req) {
        return refuse(StatusCode::FORBIDDEN, "open the launch address first");
    }
    let is_json = req
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| {
            v.trim()
                .to_ascii_lowercase()
                .starts_with("application/json")
        });
    if !is_json {
        return refuse(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "send the event as application/json",
        );
    }
    touch(&s);
    let Ok(body) = req.into_body().text(MAX_POST).await else {
        return refuse(StatusCode::PAYLOAD_TOO_LARGE, "that event is too large");
    };
    let event = match parse_event(&body) {
        Ok(e) => e,
        Err(why) => {
            return refuse(
                StatusCode::BAD_REQUEST,
                &format!(
                    "not an event: {why}; the body is JSON like {{\"event\":\"set\",\"key\":\"port\",\"text\":\"8080\"}}                      with event one of set, unset, confirm, next, back, goto"
                ),
            );
        }
    };
    match ask(&s, |tx| Msg::Event(event, tx)).await {
        Some(snap) if snap.refused.is_some() => json(StatusCode::UNPROCESSABLE_ENTITY, &snap),
        Some(snap) => json(StatusCode::OK, &snap),
        None => refuse(StatusCode::SERVICE_UNAVAILABLE, "the wizard has stopped"),
    }
}

/// `Event` as JSON. serde's `deny_unknown_fields` does not apply to a unit variant of an internally tagged enum
/// (`{"event":"next","extra":1}` would pass), so the field names are checked here against what each event takes.
fn parse_event(body: &str) -> Result<Event, String> {
    let value: serde_json::Value = serde_json::from_str(body).map_err(|e| e.to_string())?;
    let object = value.as_object().ok_or("the body is not a JSON object")?;
    let allowed: &[&str] = match object.get("event").and_then(|e| e.as_str()) {
        Some("set") => &["event", "key", "text"],
        Some("unset") => &["event", "key"],
        Some("goto") => &["event", "step"],
        Some("confirm" | "next" | "back") => &["event"],
        Some(other) => {
            let shown: String = other.chars().take(40).collect();
            return Err(format!("unknown event `{shown}`"));
        }
        None => return Err("no `event` name".into()),
    };
    if let Some(extra) = object.keys().find(|k| !allowed.contains(&k.as_str())) {
        return Err(format!("unknown field `{extra}`"));
    }
    // serde's own text can quote a value that was sent; the answer never echoes one.
    serde_json::from_value(value).map_err(|_| "a field is missing or is not text".into())
}

// Compile-checks the README's snippets (`cargo test --doc`).
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{Setup, Web};

    #[tokio::test]
    async fn the_default_idle_limit_is_thirty_minutes() {
        // Mutation pass 2026-12-28: `lib.rs` 183 (`30 * 60` to `30 + 60`) passed every socket test.
        let web = Web::start(|| {
            let schema = configurant::Schema::parse(
                "[project]\nname='demo'\nversion='0.1.0'\nsummary=''\nschema_version=1\n",
            )
            .unwrap();
            Setup {
                config: configurant::Loader::new(&schema).build().unwrap(),
                modules: None,
                needs: configurant::Needs::default(),
                file: "unused.toml".into(),
            }
        })
        .await
        .unwrap();
        assert_eq!(web.idle, Duration::from_secs(1800));
    }
}
