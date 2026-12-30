//! HTTP: the guards, and the headers of 2026-07-28.

use std::process::Child;
use std::time::{Duration, Instant};

use nethacked_agent::netconfig::{check_bind, resolve_bind_addr, DEFAULT_MCP_BIND};
use nethacked_mcp::http::{create_router, MAX_BODY_BYTES};
use serde_json::{json, Value};
use tokio::runtime::Runtime;

use crate::client::{binary, config, headers_of, send, Client, Dir, Transport};

/// A server of `dir`'s games on a port of its own.
pub struct Server {
    pub addr: String,
    _runtime: Runtime,
}

impl Server {
    pub fn start(dir: &Dir, token: Option<&str>, bind: &str) -> Self {
        let app = create_router(config(dir, false), token.map(String::from), bind).unwrap();
        let runtime = Runtime::new().unwrap();
        let listener = runtime
            .block_on(tokio::net::TcpListener::bind("127.0.0.1:0"))
            .unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        runtime.spawn(async move { axum::serve(listener, app).await.unwrap() });
        Self {
            addr,
            _runtime: runtime,
        }
    }

    fn send(&self, method: &str, headers: &str, body: &str) -> (u16, String) {
        send(&self.addr, method, headers, body)
    }

    fn post(&self, headers: &str, body: &Value) -> (u16, String) {
        self.send("POST", headers, &body.to_string())
    }
}

fn ping() -> Value {
    json!({"jsonrpc": "2.0", "id": 1, "method": "ping", "params": {}})
}

#[test]
fn a_version_header_that_is_not_served_is_400_with_no_body() {
    let dir = Dir::new();
    let server = Server::start(&dir, None, "127.0.0.1:0");
    for version in ["2024-11-05", "nonsense"] {
        let header = format!("MCP-Protocol-Version: {version}\r\n");
        assert_eq!(
            server.post(&header, &ping()),
            (400, String::new()),
            "{version}"
        );
    }
    for version in ["2025-11-25", "2025-06-18", "2025-03-26"] {
        let header = format!("MCP-Protocol-Version: {version}\r\n");
        assert_eq!(server.post(&header, &ping()).0, 200, "{version}");
    }
}

#[test]
fn initialize_over_http_keeps_to_the_versions_of_http() {
    let dir = Dir::new();
    let server = Server::start(&dir, None, "127.0.0.1:0");
    for asked in ["2024-11-05", "2026-07-28"] {
        let init = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": {"protocolVersion": asked}});
        let (code, body) = server.post("", &init);
        assert_eq!(code, 200);
        assert!(
            body.contains("\"protocolVersion\":\"2025-11-25\""),
            "{body}"
        );
    }
}

#[test]
fn the_new_revision_checks_its_headers_against_the_body() {
    let dir = Dir::new();
    let server = Server::start(&dir, None, "127.0.0.1:0");
    let mut c = Client::new(Transport::Http(server.addr.clone()), true);
    let call = c.request("tools/call", json!({"name": "list_games"}));
    let good = headers_of(&call);
    assert_eq!(server.post(&good, &call).0, 200);
    let version = "MCP-Protocol-Version: 2026-07-28\r\n";
    let wrong = [
        String::new(),
        good.replace("Mcp-Name: list_games\r\n", ""),
        good.replace("list_games", "new_game"),
        good.replace("tools/call", "tools/list"),
        good.replace(version, ""),
        good.replace(version, "MCP-Protocol-Version: 2025-11-25\r\n"),
    ];
    for headers in wrong {
        let (code, body) = server.post(&headers, &call);
        assert_eq!(code, 400, "{headers}: {body}");
        assert!(body.contains("-32020"), "{body}");
    }
    let unknown = c.request("no/such", json!({}));
    let (code, body) = server.post(&headers_of(&unknown), &unknown);
    assert_eq!(code, 404, "{body}");
    assert!(body.contains("-32601"), "{body}");
    for method in ["GET", "DELETE"] {
        assert_eq!(server.send(method, &good, "").0, 405, "{method}");
    }
}

#[test]
fn notifications_and_responses_are_202_and_bad_messages_400() {
    let dir = Dir::new();
    let server = Server::start(&dir, None, "127.0.0.1:0");
    let note = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
    assert_eq!(server.post("", &note), (202, String::new()));
    let response = json!({"jsonrpc": "2.0", "id": 3, "result": {}});
    assert_eq!(server.post("", &response), (202, String::new()));
    for bad in ["{oops", "[]", "{\"id\": 1}"] {
        let reply = server.send("POST", "", bad);
        assert_eq!(reply.0, 400, "{bad}");
        assert!(reply.1.contains("\"error\""), "{bad}: {}", reply.1);
    }
}

#[test]
fn get_and_delete_are_405() {
    let dir = Dir::new();
    let server = Server::start(&dir, None, "127.0.0.1:0");
    for method in ["GET", "DELETE"] {
        assert_eq!(server.send(method, "", "").0, 405, "{method}");
    }
}

#[test]
fn a_foreign_origin_is_403() {
    let dir = Dir::new();
    let server = Server::start(&dir, None, "127.0.0.1:0");
    for origin in [
        "http://evil.example",
        "http://localhost.evil.example",
        "http://127.0.0.1.evil.example:4001",
        "http://localhost:80@evil.example",
        "http://[::1]evil.example",
        "file://localhost",
        "null",
    ] {
        let header = format!("Origin: {origin}\r\n");
        assert_eq!(server.post(&header, &ping()).0, 403, "{origin}");
        assert_eq!(server.send("GET", &header, "").0, 403, "{origin}");
    }
    // A second, foreign, header does not hide behind a local one.
    let two = "Origin: http://localhost\r\nOrigin: http://evil.example\r\n";
    assert_eq!(server.post(two, &ping()).0, 403);
    for origin in [
        "http://localhost",
        "http://LOCALHOST:8080",
        "https://127.0.0.1:4001",
        "http://[::1]:3000",
    ] {
        let header = format!("Origin: {origin}\r\n");
        assert_eq!(server.post(&header, &ping()).0, 200, "{origin}");
    }
}

#[test]
fn an_origin_may_name_the_bound_host() {
    // The router only reads the host of `bind`; it is served on 127.0.0.1.
    let dir = Dir::new();
    let server = Server::start(&dir, None, "192.0.2.1:4001");
    let bound = "Origin: http://192.0.2.1:4001\r\n";
    assert_eq!(server.post(bound, &ping()).0, 200);
    let other = "Origin: http://192.0.2.2:4001\r\n";
    assert_eq!(server.post(other, &ping()).0, 403);
}

#[test]
fn a_token_is_required_when_set() {
    let dir = Dir::new();
    let server = Server::start(&dir, Some("made-up-test-token"), "127.0.0.1:0");
    for headers in [
        "",
        "Authorization: Bearer wrong\r\n",
        "Authorization: made-up-test-token\r\n",
    ] {
        assert_eq!(server.post(headers, &ping()).0, 401, "{headers}");
        assert_eq!(server.send("GET", headers, "").0, 401);
    }
    let good = "Authorization: Bearer made-up-test-token\r\n";
    assert_eq!(server.post(good, &ping()).0, 200);
    assert_eq!(server.send("GET", good, "").0, 405);
}

#[test]
fn a_body_over_the_limit_is_413() {
    let dir = Dir::new();
    let server = Server::start(&dir, None, "127.0.0.1:0");
    let mut huge = ping();
    huge["params"]["pad"] = "x".repeat(MAX_BODY_BYTES).into();
    assert_eq!(server.post("", &huge).0, 413);
}

#[test]
fn the_default_bind_is_loopback_and_others_need_a_token() {
    assert_eq!(
        resolve_bind_addr(&[], None, DEFAULT_MCP_BIND),
        "127.0.0.1:4001"
    );
    assert!(check_bind(DEFAULT_MCP_BIND, None).is_ok());
    assert!(check_bind("[::1]:0", None).is_ok());
    for bind in ["0.0.0.0:0", "[::]:0", "192.0.2.1:4001"] {
        let message = check_bind(bind, None).unwrap_err();
        assert!(message.contains("NETHACKED_TOKEN"), "{message}");
        assert!(check_bind(bind, Some("made-up-test-token")).is_ok());
    }
    assert!(check_bind("nonsense", None).is_err());
}

fn ends(child: &mut Child) {
    let started = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if started.elapsed() > Duration::from_secs(60) {
            let _ = child.kill();
            panic!("the server did not end");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn the_binary_refuses_to_serve_beyond_loopback_without_a_token() {
    let dir = Dir::new();
    let mut child = binary(&dir, &["--http", "--bind", "0.0.0.0:0"])
        .spawn()
        .unwrap();
    ends(&mut child);
    let out = child.wait_with_output().unwrap();
    assert!(!out.status.success());
    let message = String::from_utf8_lossy(&out.stderr);
    assert!(message.contains("set NETHACKED_TOKEN"), "{message}");
    assert!(!message.contains("listening"), "{message}");
}

/// SIGTERM stops the server in order, so its directory is free and its games written.
#[cfg(unix)]
#[test]
fn a_told_server_ends_in_order() {
    use std::io::{BufRead, BufReader};
    let dir = Dir::new();
    let mut child = binary(&dir, &["--http", "--bind", "127.0.0.1:0"])
        .spawn()
        .unwrap();
    let mut said = String::new();
    BufReader::new(child.stderr.take().unwrap())
        .read_line(&mut said)
        .unwrap();
    let addr = said
        .split("http://")
        .nth(1)
        .and_then(|s| s.split('/').next());
    let addr = addr.unwrap_or_else(|| panic!("{said}")).to_string();
    let mut c = Client::new(Transport::Http(addr), true);
    let game = c.begin(1);
    // SAFETY: the pid is that of the child this test started and has not waited for
    unsafe { libc::kill(child.id() as libc::pid_t, libc::SIGTERM) };
    ends(&mut child);
    assert!(child.wait().unwrap().success());
    let mut c = Client::direct(&dir, true);
    c.ok("observe", json!({"game": game}));
}
