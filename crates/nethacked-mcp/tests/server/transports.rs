//! The same tools over the standard streams and over HTTP, and the protocol's own words.

use nethacked_mcp::protocol::MODERN;
use serde_json::{json, Value};

use crate::client::{Client, Dir, Transport};
use crate::http::Server;
use crate::tools::play_each_tool;

#[test]
fn each_tool_answers_over_the_standard_streams() {
    for modern in [false, true] {
        let dir = Dir::new();
        play_each_tool(&mut Client::stdio(&dir, modern));
    }
}

#[test]
fn each_tool_answers_over_http() {
    for modern in [false, true] {
        let dir = Dir::new();
        let server = Server::start(&dir, None, "127.0.0.1:0");
        let transport = Transport::Http(server.addr.clone());
        play_each_tool(&mut Client::new(transport, modern));
    }
}

#[test]
fn initialize_agrees_to_an_older_version_it_knows() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, false);
    let mut answer = |asked: &str| {
        let result = c.result("initialize", json!({"protocolVersion": asked}));
        assert_eq!(result["serverInfo"]["name"], "nethacked-mcp");
        assert!(result["capabilities"]["tools"].is_object());
        result["protocolVersion"].as_str().unwrap().to_string()
    };
    for known in ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"] {
        assert_eq!(answer(known), known);
    }
    assert_eq!(answer(MODERN), "2025-11-25");
    assert_eq!(answer("1999-01-01"), "2025-11-25");
}

#[test]
fn the_new_revision_is_discovered_and_says_how_long_a_list_lasts() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let found = c.result("server/discover", json!({}));
    assert_eq!(found["supportedVersions"], json!([MODERN]));
    let info = &found["_meta"]["io.modelcontextprotocol/serverInfo"];
    assert_eq!(info["name"], "nethacked-mcp");
    for (method, params, kept) in [
        ("server/discover", json!({}), true),
        ("tools/list", json!({}), true),
        ("resources/list", json!({}), true),
        (
            "resources/read",
            json!({"uri": "nethacked://commands.json"}),
            true,
        ),
        ("tools/call", json!({"name": "list_games"}), false),
    ] {
        let result = c.result(method, params);
        assert_eq!(result["ttlMs"].is_u64(), kept, "{method}");
        assert_eq!(result["cacheScope"].is_string(), kept, "{method}");
    }
    // the new revision has neither
    for method in ["initialize", "ping"] {
        let request = c.request(method, json!({}));
        assert_eq!(c.exchange(&request)["error"]["code"], -32601, "{method}");
    }
    let meta = json!({"io.modelcontextprotocol/protocolVersion": "2027-01-01"});
    let request = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list",
        "params": {"_meta": meta}});
    let error = c.exchange(&request)["error"].clone();
    assert_eq!(error["code"], -32022);
    assert_eq!(error["data"]["requested"], "2027-01-01");
    assert_eq!(error["data"]["supported"][0], MODERN);
}

#[test]
fn malformed_input_gets_errors_and_notifications_none() {
    let dir = Dir::new();
    let mut games = nethacked_mcp::Games::new(crate::client::config(&dir, false)).unwrap();
    let mut reply = |line: Result<&str, ()>| nethacked_mcp::protocol::handle(&mut games, line);
    assert_eq!(reply(Ok("{oops")).unwrap()["error"]["code"], -32700);
    assert_eq!(reply(Err(())).unwrap()["error"]["code"], -32700);
    let bad = reply(Ok(r#"{"jsonrpc":"2.0","id":"a"}"#)).unwrap();
    assert_eq!(
        (&bad["error"]["code"], &bad["id"]),
        (&json!(-32600), &json!("a"))
    );
    for line in [
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        r#"{"jsonrpc":"2.0","method":"no/such"}"#,
    ] {
        assert!(reply(Ok(line)).is_none(), "{line}");
    }
    let null = reply(Ok(r#"{"jsonrpc":"2.0","id":null,"method":"ping"}"#)).unwrap();
    assert_eq!((&null["id"], &null["result"]), (&Value::Null, &json!({})));
    let unknown = reply(Ok(r#"{"jsonrpc":"2.0","id":1,"method":"no/such"}"#)).unwrap();
    assert_eq!(unknown["error"]["code"], -32601);
}
