//! The headers of 2026-07-28, which repeat what the body says so that a middle box can
//! read it: a request whose headers and body differ is refused.

use axum::http::HeaderMap;
use nethacked_agent::rpc::RpcRequest;
use serde_json::Value;

use crate::protocol::version_of;

pub(crate) const HEADER_MISMATCH: i64 = -32020;

const SENTINEL: (&str, &str) = ("=?base64?", "?=");

/// The value of the header `name`, when there is one and it is text.
fn header<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    let mut all = headers.get_all(name).iter();
    let one = all.next().filter(|_| all.next().is_none())?;
    one.to_str().ok()
}

fn sextet(c: u8) -> Option<u32> {
    let n = match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        _ => return None,
    };
    Some(u32::from(n))
}

/// Standard Base64, padded or not.
fn base64(text: &str) -> Option<String> {
    let (mut bits, mut held, mut bytes) = (0u32, 0u32, Vec::new());
    for c in text.trim_end_matches('=').bytes() {
        bits = (bits << 6 | sextet(c)?) & 0xff_ffff;
        held += 6;
        if held >= 8 {
            held -= 8;
            bytes.push((bits >> held) as u8);
        }
    }
    String::from_utf8(bytes).ok()
}

/// A header's value as the client meant it: a value that is no plain ASCII comes encoded.
fn decoded(value: &str) -> Option<String> {
    let inside = value.strip_prefix(SENTINEL.0);
    match inside.and_then(|v| v.strip_suffix(SENTINEL.1)) {
        Some(encoded) => base64(encoded),
        None => Some(value.to_string()),
    }
}

/// `Err` says which header does not say what the body says.
pub(crate) fn check_headers(headers: &HeaderMap, request: &RpcRequest) -> Result<(), String> {
    let wrong = |name: &str| format!("Header mismatch: {name} does not say what the body says");
    let version = version_of(&request.params).and_then(Value::as_str);
    if version.is_none() || header(headers, "mcp-protocol-version") != version {
        return Err(wrong("MCP-Protocol-Version"));
    }
    if header(headers, "mcp-method") != Some(request.method.as_str()) {
        return Err(wrong("Mcp-Method"));
    }
    let named = match request.method.as_str() {
        "tools/call" => "name",
        "resources/read" => "uri",
        _ => return Ok(()),
    };
    let wanted = request.params.get(named).and_then(Value::as_str);
    let given = header(headers, "mcp-name").and_then(decoded);
    match given.is_some() && given.as_deref() == wanted {
        true => Ok(()),
        false => Err(wrong("Mcp-Name")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_encoded_name_is_read() {
        // the example of the specification
        let greeting = "=?base64?SGVsbG8sIOS4lueVjA==?=";
        assert_eq!(decoded(greeting).as_deref(), Some("Hello, 世界"));
        assert_eq!(decoded("command").as_deref(), Some("command"));
        assert_eq!(decoded("=?base64?!!?="), None);
    }
}
