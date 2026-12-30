//! Over MCP: an action takes a carried item by its index, and a reset game
//! keeps the session's dev mode.

use nethacked_agent::mcp::handle_mcp_request;
use nethacked_agent::AgentSession;
use serde_json::{json, Value};

/// The server's reply to one call.
fn reply(s: &mut AgentSession, tool: &str, args: Value) -> Value {
    let req = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {"name": tool, "arguments": args}});
    handle_mcp_request(s, &req.to_string()).expect("a reply")
}

/// The result of a call that succeeds.
fn call(s: &mut AgentSession, tool: &str, args: Value) -> Value {
    let reply = reply(s, tool, args);
    assert!(reply.get("error").is_none(), "{reply}");
    assert_ne!(reply["result"]["isError"], true, "{reply}");
    reply["result"].clone()
}

// C: wield.c dowieldquiver (`Q`): the item by carried index, as the other
// equipment actions take it; the session turns it into the item token
#[test]
fn a_step_readies_a_carried_index() {
    let mut s = AgentSession::new(43).unwrap();
    let quiver = |index: u32| json!({"action": "quiver", "index": index});
    let said = call(&mut s, "nethacked_step", quiver(1)).to_string();
    assert!(said.contains("b - a +0 dagger (at the ready)."), "{said}");
    let refused = reply(&mut s, "nethacked_step", quiver(99)).to_string();
    assert!(
        refused.contains("quiver: no carried item at index 99"),
        "{refused}"
    );
}

#[test]
fn a_reset_game_still_takes_stage() {
    let mut s = AgentSession::new(42).unwrap();
    s.set_dev(true);
    for (tool, args) in [
        ("nethacked_reset_game", json!({"seed": 1})),
        (
            "nethacked_reset_with_character",
            json!({"seed": 1, "role": "valkyrie"}),
        ),
    ] {
        call(&mut s, tool, args);
        let stage = json!({"action": "stage", "text": "{}"});
        call(&mut s, "nethacked_step", stage);
    }
}
