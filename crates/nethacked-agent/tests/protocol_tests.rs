//! Protocol-level hardening tests for session, rpc helpers and stdio loop.

use nethacked_agent::jsonrpc::{handle_jsonrpc_line, handle_jsonrpc_request};
use nethacked_agent::rpc::{
    parse_direction, parse_request, INVALID_PARAMS, INVALID_REQUEST, PARSE_ERROR,
};
use nethacked_agent::stdio::serve_lines;
use nethacked_agent::{ActionArgs, AgentSession};
use nethacked_sim::{ActionAst, Direction};
use serde_json::json;
use std::io::Cursor;

/// The reply to one `nethacked.step`.
fn step(s: &mut AgentSession, params: serde_json::Value) -> serde_json::Value {
    let request = json!({"jsonrpc":"2.0","id":1,"method":"nethacked.step","params":params});
    handle_jsonrpc_request(s, &request.to_string()).unwrap()
}

#[test]
fn inspect_tile_out_of_bounds_is_error_not_panic() {
    let session = AgentSession::new(42).unwrap();
    assert!(session.inspect_tile(1000, 0).is_err());
    assert!(session.inspect_tile(0, 21).is_err());
    assert!(session.inspect_tile(5, 5).is_ok());
}

#[test]
fn parse_request_classifies_errors() {
    let e = parse_request(Ok("{not json")).unwrap_err();
    assert_eq!(e["error"]["code"], PARSE_ERROR);
    assert!(e["id"].is_null());

    let e = parse_request(Err(())).unwrap_err();
    assert_eq!(e["error"]["code"], PARSE_ERROR);

    let e = parse_request(Ok(r#"{"jsonrpc":"2.0","id":7}"#)).unwrap_err();
    assert_eq!(e["error"]["code"], INVALID_REQUEST);
    assert_eq!(e["id"], 7);

    let e = parse_request(Ok(r#"[1,2]"#)).unwrap_err();
    assert_eq!(e["error"]["code"], INVALID_REQUEST);

    let r = parse_request(Ok(r#"{"jsonrpc":"2.0","id":0,"method":"ping"}"#)).unwrap();
    assert_eq!(r.id, Some(serde_json::json!(0)));
    assert_eq!(r.method, "ping");

    let r = parse_request(Ok(
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
    ))
    .unwrap();
    assert!(r.id.is_none());
}

#[test]
fn parse_direction_covers_eight_ways() {
    assert_eq!(parse_direction("northeast"), Some(Direction::NorthEast));
    assert_eq!(parse_direction("b"), Some(Direction::SouthWest));
    assert_eq!(parse_direction("up"), None);
}

#[test]
fn serve_lines_survives_invalid_utf8() {
    let mut input: Vec<u8> = vec![0xff, 0xfe, b'\n'];
    input.extend_from_slice(b"hello\n\n");
    let mut out = Vec::new();
    serve_lines(Cursor::new(input), &mut out, |line| match line {
        Ok(s) => Some(format!("ok:{s}")),
        Err(()) => Some("bad".to_string()),
    })
    .unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "bad\nok:hello\n");
}

#[test]
fn a_kick_off_map_is_invalid_params() {
    let mut world = nethacked_sim::SimulationWorld::new_with_seed(42);
    let pid = world.player_id;
    world.arena.actors.get_mut(pid).unwrap().coord = nethacked_sim::Coord::new(79, 20).unwrap();
    let mut s = AgentSession::new_with_world(world).unwrap();
    let r = step(&mut s, json!({"action":"kick_east"}));
    assert_eq!(r["error"]["code"], INVALID_PARAMS);
}

#[test]
fn jsonrpc_robustness() {
    let mut s = AgentSession::new(42).unwrap();
    let r = handle_jsonrpc_request(&mut s, "nope").unwrap();
    assert_eq!(r["error"]["code"], PARSE_ERROR);
    let r = handle_jsonrpc_line(&mut s, Err(())).unwrap();
    assert_eq!(r["error"]["code"], PARSE_ERROR);
    assert!(handle_jsonrpc_request(
        &mut s,
        r#"{"jsonrpc":"2.0","method":"nethacked.step","params":{"action":"wait"}}"#
    )
    .is_none());
    let r = handle_jsonrpc_request(
        &mut s,
        r#"{"jsonrpc":"2.0","id":1,"method":"nethacked.inspectTile","params":{"x":1000,"y":0}}"#,
    )
    .unwrap();
    assert_eq!(r["error"]["code"], INVALID_PARAMS);
    let r = handle_jsonrpc_request(
        &mut s,
        r#"{"jsonrpc":"2.0","id":2,"method":"nethacked.step","params":{"action":"dance"}}"#,
    )
    .unwrap();
    assert_eq!(r["error"]["code"], INVALID_PARAMS);
    let r = handle_jsonrpc_request(
        &mut s,
        r#"{"jsonrpc":"2.0","id":3,"method":"nethacked.step","params":{"action":"northeast"}}"#,
    )
    .unwrap();
    assert!(r.get("result").is_some());
}

#[test]
fn quiver_takes_a_carried_index_over_the_text_apis() {
    // C wield.c dowieldquiver (`Q`) readies the carried object the player
    // names; the text APIs name it by index, as every other M3 action does.
    let dagger = |s: &AgentSession| {
        let w = s.world();
        w.arena.items_carried_by(w.player_id)[1]
    };
    let mut s = AgentSession::new(42).unwrap();
    let r = handle_jsonrpc_request(
        &mut s,
        r#"{"jsonrpc":"2.0","id":1,"method":"nethacked.step","params":{"action":"quiver","index":1}}"#,
    )
    .unwrap();
    assert!(r.get("result").is_some(), "{r}");
    let events = s.get_observation().last_events;
    let said = nethacked_agent::step_messages(&events, s.world().player_id, s.world().locale);
    let said = said.join(" ");
    assert!(said.contains("+0 dagger (at the ready)."), "{said}");
    assert_eq!(s.world().uquiver(), Some(dagger(&s)), "JSON-RPC");
    // quivercount by index too; an index past the pack is refused.
    let args = ActionArgs {
        index: Some(1),
        text: Some("1".into()),
        ..ActionArgs::default()
    };
    let count = ActionAst::QuiverCount {
        item: dagger(&s),
        count: 1,
    };
    assert_eq!(s.parse_named("quivercount", &args), Ok(count));
    let far = ActionArgs {
        index: Some(99),
        ..ActionArgs::default()
    };
    let err = s.parse_named("quiver", &far).unwrap_err();
    assert_eq!(err, "quiver: no carried item at index 99");
}

#[test]
fn an_index_must_be_a_number() {
    let mut s = AgentSession::new(42).unwrap();
    let r = step(&mut s, json!({"action":"eat","index":"3"}));
    assert_eq!(r["error"]["code"], INVALID_PARAMS);
}

#[test]
fn cast_accepts_a_diagonal_and_rejects_garbage() {
    let mut s = AgentSession::new(42).unwrap();
    let ok = step(&mut s, json!({"action":"cast","direction":"northwest"}));
    assert!(ok.get("result").is_some());
    let bad = step(&mut s, json!({"action":"cast","direction":"sideways"}));
    assert_eq!(bad["error"]["code"], INVALID_PARAMS);
}

#[test]
fn jsonrpc_accepts_move_prefixed_names() {
    let mut s = AgentSession::new(42).unwrap();
    let r = handle_jsonrpc_request(
        &mut s,
        r#"{"jsonrpc":"2.0","id":1,"method":"nethacked.step","params":{"action":"move_north"}}"#,
    )
    .unwrap();
    assert!(r.get("result").is_some());
}
