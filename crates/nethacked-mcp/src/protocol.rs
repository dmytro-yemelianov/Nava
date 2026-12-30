//! MCP over JSON-RPC 2.0, the revision 2026-07-28 and the older ones with `initialize`. A
//! request is served by its own words: with a protocol version in its `_meta` it is of the
//! new revision, without it of the older ones. No state between requests but the games'.

use nethacked_agent::rpc::{
    self, error_response, result_response, RpcRequest, INVALID_PARAMS, METHOD_NOT_FOUND,
};
use serde_json::{json, Value};

use crate::server::Games;
use crate::{resources, server};

/// The revision with no `initialize`.
pub const MODERN: &str = "2026-07-28";

/// The protocol versions `initialize` agrees to, the latest first; the last one is served
/// over stdio only.
pub const OLDER: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

pub(crate) const UNSUPPORTED_VERSION: i64 = -32022;

const VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";
/// How long a client may keep a list, in milliseconds: they change with the server alone.
const TTL_MS: u64 = 3_600_000;

const INSTRUCTIONS: &str = "Begin with new_game, then play with command and answer. A reply \
     holds what the hero knows and no more. resources: commands.json lists the commands.";

/// The version a request names in its `_meta`, which only the new revision does.
pub(crate) fn version_of(params: &Value) -> Option<&Value> {
    params.get("_meta")?.get(VERSION_KEY)
}

fn server_info() -> Value {
    json!({ "name": "nethacked-mcp", "version": env!("CARGO_PKG_VERSION") })
}

fn capabilities() -> Value {
    json!({ "tools": {}, "resources": {} })
}

/// The version the client asks for when the server knows it, else the latest.
fn initialize(params: &Value) -> Value {
    let asked = params.get("protocolVersion").and_then(Value::as_str);
    let version = OLDER.iter().find(|v| Some(**v) == asked);
    json!({
        "protocolVersion": version.unwrap_or(&OLDER[0]),
        "capabilities": capabilities(),
        "serverInfo": server_info(),
    })
}

/// The reply to one line of input; `None` for a notification.
pub fn handle(games: &mut Games, line: Result<&str, ()>) -> Option<Value> {
    let request = match rpc::parse_request(line) {
        Ok(request) => request,
        Err(error) => return Some(error),
    };
    let RpcRequest { id, method, params } = request;
    // a notification asks for nothing that this server does
    let id = id?;
    let version = version_of(&params);
    if let Some(asked) = version.filter(|v| v.as_str() != Some(MODERN)) {
        return Some(unsupported(id, asked));
    }
    let modern = version.is_some();
    let reply = match modern {
        true => new_revision(games, &method, &params),
        false => older(games, &method, &params),
    };
    Some(match reply {
        Ok(result) => result_response(id, result),
        Err((code, message)) => error_response(id, code, message),
    })
}

fn unsupported(id: Value, asked: &Value) -> Value {
    let supported: Vec<&str> = std::iter::once(MODERN)
        .chain(OLDER.iter().copied())
        .collect();
    let message = "Unsupported protocol version".to_string();
    let mut reply = error_response(id, UNSUPPORTED_VERSION, message);
    reply["error"]["data"] = json!({ "supported": supported, "requested": asked });
    reply
}

type Reply = Result<Value, (i64, String)>;

fn not_found(method: &str) -> (i64, String) {
    (METHOD_NOT_FOUND, format!("Method '{method}' not found"))
}

fn older(games: &mut Games, method: &str, params: &Value) -> Reply {
    match method {
        "initialize" => Ok(initialize(params)),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": server::tools(games) })),
        "tools/call" => call(games, params),
        "resources/list" => Ok(resources::list()),
        "resources/read" => resources::read(params, false),
        _ => Err(not_found(method)),
    }
}

fn new_revision(games: &mut Games, method: &str, params: &Value) -> Reply {
    let (mut result, kept) = match method {
        "server/discover" => {
            let discovered = json!({
                "supportedVersions": [MODERN],
                "capabilities": capabilities(),
                "instructions": INSTRUCTIONS,
            });
            (discovered, true)
        }
        "tools/list" => (json!({ "tools": server::tools(games) }), true),
        "tools/call" => (call(games, params)?, false),
        "resources/list" => (resources::list(), true),
        "resources/read" => (resources::read(params, true)?, true),
        _ => return Err(not_found(method)),
    };
    result["resultType"] = json!("complete");
    result["_meta"] = json!({ "io.modelcontextprotocol/serverInfo": server_info() });
    if kept {
        result["ttlMs"] = json!(TTL_MS);
        result["cacheScope"] = json!("private");
    }
    Ok(result)
}

/// `tools/call`: an unknown tool and a malformed call are errors of the protocol; what the
/// tool refuses is its result.
fn call(games: &mut Games, params: &Value) -> Reply {
    let invalid = |message: String| (INVALID_PARAMS, message);
    let name = params.get("name").and_then(Value::as_str);
    let name = name.ok_or_else(|| invalid("tools/call requires params.name".into()))?;
    if !server::tools(games).iter().any(|t| t["name"] == name) {
        return Err(invalid(format!("Unknown tool: {name}")));
    }
    let empty = json!({});
    let arguments = params.get("arguments").unwrap_or(&empty).as_object();
    let arguments = arguments.ok_or_else(|| invalid("params.arguments is no object".into()))?;
    Ok(match server::call(games, name, arguments) {
        Ok(structured) => json!({
            "content": [ { "type": "text", "text": structured.to_string() } ],
            "structuredContent": structured,
            "isError": false,
        }),
        Err(message) => json!({
            "content": [ { "type": "text", "text": message } ],
            "isError": true,
        }),
    })
}
