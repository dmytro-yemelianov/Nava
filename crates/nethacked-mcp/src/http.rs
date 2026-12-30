//! MCP's Streamable HTTP transport at `/mcp`: one JSON-RPC message a POST, answered as
//! JSON (no SSE), no session id. The revision 2026-07-28 checks its headers against the
//! body; the older ones are served as they were.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::{
    body::{to_bytes, Body},
    extract::{Request, State},
    http::{header, HeaderMap, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::post,
    Json, Router,
};
use nethacked_agent::netconfig::bearer_ok;
use nethacked_agent::rpc::{error_response, parse_request, METHOD_NOT_FOUND};
use serde_json::{json, Value};

use crate::headers::{check_headers, HEADER_MISMATCH};
use crate::http_gate as gate;
use crate::protocol::{version_of, MODERN, OLDER, UNSUPPORTED_VERSION};
use crate::server::Config;
use crate::thread::{GamesThread, Lines};

/// The largest request body that is read.
pub const MAX_BODY_BYTES: usize = 64 * 1024;

const VERSION_HEADER: &str = "mcp-protocol-version";

#[derive(Clone)]
struct App {
    games: Lines,
    token: Option<Arc<str>>,
    bound_host: Arc<str>,
}

/// The older versions that this transport has.
fn older_served() -> &'static [&'static str] {
    &OLDER[..3]
}

/// The router of `/mcp` over its own games. `bind` is the address it is served on: its
/// host is, with the loopback names, what an `Origin` header may name.
pub fn create_router(config: Config, token: Option<String>, bind: &str) -> Result<Router, String> {
    // the thread ends with the router's last sender, and writes its games then
    let games = GamesThread::start(config)?;
    Ok(router(games.lines, token, bind))
}

pub(crate) fn router(games: Lines, token: Option<String>, bind: &str) -> Router {
    let bound_host = bind.rsplit_once(':').map_or(bind, |(host, _)| host);
    let app = App {
        games,
        token: token.map(Arc::from),
        bound_host: Arc::from(bound_host),
    };
    // Only POST: axum answers 405 to GET and DELETE.
    Router::new()
        .route("/mcp", post(post_mcp))
        .layer(middleware::from_fn_with_state(app.clone(), guard))
        .with_state(app)
}

/// Binds `addrs` and serves `app` behind the gate until the process ends.
pub(crate) async fn listen(app: Router, addrs: &[SocketAddr], bind: &str) -> Result<(), String> {
    let listener = tokio::net::TcpListener::bind(addrs)
        .await
        .map_err(|e| format!("failed to bind {bind}: {e}"))?;
    let local = listener.local_addr().map_err(|e| e.to_string())?;
    eprintln!("nethacked-mcp listening on http://{local}/mcp");
    let inner = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| format!("failed to bind the loopback listener: {e}"))?;
    let inner_addr = inner.local_addr().map_err(|e| e.to_string())?;
    tokio::spawn(gate::serve(listener, inner_addr, gate::LIMITS));
    axum::serve(inner, app)
        .await
        .map_err(|e| format!("HTTP server error: {e}"))
}

/// Whether `origin` (`scheme://host[:port]`) names a loopback host or `bound`.
fn origin_allowed(origin: &str, bound: &str) -> bool {
    let Some(rest) = origin
        .strip_prefix("http://")
        .or_else(|| origin.strip_prefix("https://"))
    else {
        return false;
    };
    let end = match rest.strip_prefix('[') {
        Some(v6) => v6.find(']').map(|i| i + 2),
        None => Some(rest.find(':').unwrap_or(rest.len())),
    };
    let Some((host, port)) = end.map(|i| rest.split_at(i)) else {
        return false;
    };
    let port_ok = port.is_empty()
        || port
            .strip_prefix(':')
            .is_some_and(|p| p.parse::<u16>().is_ok());
    let loopback = host.eq_ignore_ascii_case("localhost")
        || host
            .trim_start_matches('[')
            .trim_end_matches(']')
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback());
    port_ok && (loopback || host.eq_ignore_ascii_case(bound))
}

/// Every request, whatever its method: a foreign `Origin` is 403 (DNS
/// rebinding), then a missing or wrong token 401.
async fn guard(State(app): State<App>, request: Request, next: Next) -> Response {
    let foreign = request
        .headers()
        .get_all(header::ORIGIN)
        .iter()
        .any(|o| !o.to_str().is_ok_and(|o| origin_allowed(o, &app.bound_host)));
    if foreign {
        return StatusCode::FORBIDDEN.into_response();
    }
    if !bearer_ok(request.headers(), app.token.as_deref()) {
        let challenge = [(header::WWW_AUTHENTICATE, "Bearer")];
        return (StatusCode::UNAUTHORIZED, challenge).into_response();
    }
    next.run(request).await
}

/// Whether the request is of 2026-07-28, by its headers or its body.
fn is_modern(headers: &HeaderMap, message: &Value) -> bool {
    let header = headers.get(VERSION_HEADER);
    header.is_some_and(|v| v == MODERN) || version_of(&message["params"]).is_some()
}

/// Without the header the version is 2025-03-26, which is served.
fn version_served(headers: &HeaderMap) -> bool {
    headers
        .get_all(VERSION_HEADER)
        .iter()
        .all(|v| v.to_str().is_ok_and(|v| older_served().contains(&v)))
}

/// A client's answer to a request of the server: no method, and an outcome.
fn is_response(message: &Value) -> bool {
    message.get("method").is_none()
        && (message.get("result").is_some() || message.get("error").is_some())
}

/// `initialize` may agree to a version that only stdio serves: HTTP does not.
fn keep_to_http_versions(reply: &mut Value) {
    if let Some(version) = reply.pointer_mut("/result/protocolVersion") {
        if !version
            .as_str()
            .is_some_and(|v| older_served().contains(&v))
        {
            *version = json!(older_served()[0]);
        }
    }
}

/// The status of a reply of the new revision.
fn status_of(reply: &Value) -> StatusCode {
    match reply["error"]["code"].as_i64() {
        Some(METHOD_NOT_FOUND) => StatusCode::NOT_FOUND,
        Some(UNSUPPORTED_VERSION | HEADER_MISMATCH) => StatusCode::BAD_REQUEST,
        _ => StatusCode::OK,
    }
}

async fn post_mcp(State(app): State<App>, headers: HeaderMap, body: Body) -> Response {
    let Ok(bytes) = to_bytes(body, MAX_BODY_BYTES).await else {
        return (StatusCode::PAYLOAD_TOO_LARGE, "request body too large").into_response();
    };
    let line = String::from_utf8(bytes.to_vec()).map_err(|_| ());
    let parsed = line.as_deref().ok();
    let message: Value = parsed
        .and_then(|l| serde_json::from_str(l).ok())
        .unwrap_or(Value::Null);
    let modern = is_modern(&headers, &message);
    if !modern && !version_served(&headers) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    if is_response(&message) {
        return StatusCode::ACCEPTED.into_response();
    }
    // A message that is no JSON-RPC request is 400, with the error as its body.
    let request = parse_request(line.as_deref().map_err(|_| ()));
    let malformed = request.is_err();
    if let Some(request) = request.ok().filter(|_| modern) {
        let Some(id) = request.id.clone() else {
            return StatusCode::ACCEPTED.into_response();
        };
        if let Err(why) = check_headers(&headers, &request) {
            let error = error_response(id, HEADER_MISMATCH, why);
            return (StatusCode::BAD_REQUEST, Json(error)).into_response();
        }
    }
    let Some(answer) = app.games.send(line) else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    match answer.await {
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        Ok(None) => StatusCode::ACCEPTED.into_response(),
        Ok(Some(error)) if malformed => (StatusCode::BAD_REQUEST, Json(error)).into_response(),
        Ok(Some(mut reply)) => {
            keep_to_http_versions(&mut reply);
            let status = if modern {
                status_of(&reply)
            } else {
                StatusCode::OK
            };
            (status, Json(reply)).into_response()
        }
    }
}
