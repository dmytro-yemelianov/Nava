//! Each tool: what it gives, what it refuses, in both revisions.

use serde_json::{json, Value};

use crate::client::{Client, Dir};

#[test]
fn each_tool_answers_in_both_revisions() {
    for modern in [false, true] {
        let dir = Dir::new();
        play_each_tool(&mut Client::direct(&dir, modern));
    }
}

/// A game through every tool of the normal mode.
pub fn play_each_tool(c: &mut Client) {
    let new = c.ok(
        "new_game",
        json!({"seed": 1, "role": "valkyrie", "name": "Ada"}),
    );
    let game = new["game"].as_str().unwrap().to_string();
    assert_eq!(new["outcome"], "done");
    assert_eq!(new["windows"][0]["after"], 0, "the legend comes first");
    assert!(
        new["messages"][0].as_str().unwrap().contains("Ada"),
        "{new}"
    );
    let rows = new["state"]["map"].as_array().unwrap();
    assert!(rows[1].as_str().unwrap().contains("0123456789"), "{new}");

    let searched = c.ok("command", json!({"game": game, "command": "search"}));
    assert_eq!(searched["state"]["turn"], 2);
    let drop = c.ok("command", json!({"game": game, "command": "drop"}));
    assert_eq!(drop["outcome"], "ask");
    assert_eq!(drop["ask"]["kind"], "item");
    let kept = c.ok("observe", json!({"game": game}));
    assert_eq!(kept["ask"], drop["ask"]);
    let escaped = c.ok("answer", json!({"game": game, "answers": [null]}));
    assert!(escaped.get("ask").is_none(), "{escaped}");

    let hero = &new["state"]["hero"];
    let here = json!({"game": game, "x": hero["x"], "y": hero["y"]});
    let looked = c.ok("look_at", here);
    assert!(looked["what"].as_str().unwrap().contains("Ada"), "{looked}");
    let rows = c.ok("inventory", json!({"game": game}));
    assert!(rows.to_string().contains("spear"), "{rows}");
    c.ok("discoveries", json!({"game": game}));
    let messages = c.ok("messages", json!({"game": game}));
    assert!(!messages["messages"].as_array().unwrap().is_empty());
    c.ok("set_option", json!({"game": game, "option": "!autopickup"}));
    let listed = c.ok("list_games", json!({}));
    let row = &listed["games"][0];
    assert_eq!(row["game"], json!(game));
    assert_eq!(
        (&row["name"], &row["role"]),
        (&json!("Ada"), &json!("Valkyrie"))
    );
    assert_eq!((&row["turn"], &row["over"]), (&json!(2), &json!(false)));
    let saved = c.ok("command", json!({"game": game, "command": "save"}));
    let saved = match saved["outcome"].as_str() {
        Some("ask") => c.ok("answer", json!({"game": game, "answers": ["y"]})),
        _ => saved,
    };
    assert_eq!(saved["outcome"], "saved", "{saved}");
    let again = c.ok("observe", json!({"game": game}));
    assert_eq!(again["state"]["turn"], 2);
}

#[test]
fn an_argument_the_tool_does_not_have_is_named() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let game = c.begin(1);
    let refused = [
        ("observe", json!({"game": game, "colour": true}), "`colour`"),
        ("command", json!({"game": game}), "`command`"),
        (
            "command",
            json!({"game": game, "command": "search", "count": "3"}),
            "`count`",
        ),
        ("answer", json!({"game": game, "answers": [1]}), "`answers`"),
        ("new_game", json!({"wizard": true}), "`wizard`"),
        ("new_game", json!({"role": "convict"}), "convict"),
        ("new_game", json!({"language": "fr"}), "fr"),
        ("new_game", json!({"options": ["xyzzy"]}), "xyzzy"),
        ("new_game", json!({"pack": "../x"}), "../x"),
        (
            "set_option",
            json!({"game": game, "option": "xyzzy"}),
            "xyzzy",
        ),
        ("look_at", json!({"game": game, "x": 80, "y": 0}), "79"),
    ];
    for (tool, arguments, named) in refused {
        let why = c.call(tool, arguments).expect_err(tool);
        assert!(why.contains(named), "{tool}: {why}");
    }
    // the refusals changed nothing
    assert_eq!(
        c.ok("list_games", json!({}))["games"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn an_id_that_is_no_id_reaches_no_file() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    std::fs::write(dir.0.join("x.game"), "{}\n").unwrap();
    for id in [
        "../x",
        "..",
        "",
        "A",
        "0123456789abcdef0123456789abcdeF",
        "a/../../x",
    ] {
        let why = c.call("observe", json!({"game": id})).unwrap_err();
        assert!(why.contains("is not the id of a game"), "{id}: {why}");
    }
    let unknown = "0123456789abcdef0123456789abcdef";
    let why = c.call("observe", json!({"game": unknown})).unwrap_err();
    assert!(why.contains("No game"), "{why}");
}

#[test]
fn an_unknown_tool_and_a_malformed_call_are_errors_of_the_protocol() {
    for modern in [false, true] {
        let dir = Dir::new();
        let mut c = Client::direct(&dir, modern);
        for params in [
            json!({"name": "nethacked_step", "arguments": {}}),
            json!({"name": "stage", "arguments": {}}),
            json!({"name": "inspect_tile", "arguments": {}}),
            json!({"arguments": {}}),
            json!({"name": "observe", "arguments": []}),
        ] {
            let request = c.request("tools/call", params);
            let reply = c.exchange(&request);
            assert_eq!(reply["error"]["code"], -32602, "{reply}");
        }
    }
}

fn names(c: &mut Client) -> Vec<Value> {
    let list = c.result("tools/list", json!({}));
    let tools = list["tools"].as_array().unwrap();
    tools.iter().map(|t| t["name"].clone()).collect()
}

#[test]
fn dev_mode_adds_stage_and_inspect_tile_and_nothing_else() {
    let (plain, dev) = (Dir::new(), Dir::new());
    let normal = names(&mut Client::direct(&plain, true));
    let mut c = Client::dev(&dev);
    let more = names(&mut c);
    assert_eq!(more[..normal.len()], normal[..]);
    assert_eq!(
        more[normal.len()..],
        [json!("stage"), json!("inspect_tile")]
    );
    let game = c.begin(1);
    let scene = json!({"items": [{"name": "apple"}]});
    c.ok("stage", json!({"game": game, "stage": scene}));
    let rows = c.ok("inventory", json!({"game": game}));
    assert!(rows.to_string().contains("apple"), "{rows}");
    c.ok("inspect_tile", json!({"game": game, "x": 1, "y": 1}));
}

#[test]
fn the_commands_are_named_in_the_schema() {
    let dir = Dir::new();
    let mut c = Client::direct(&dir, true);
    let list = c.result("tools/list", json!({}));
    let tools = list["tools"].as_array().unwrap();
    let command = tools.iter().find(|t| t["name"] == "command").unwrap();
    let names = command["inputSchema"]["properties"]["command"]["enum"]
        .as_array()
        .unwrap();
    for name in [
        "north",
        "southwest",
        "search",
        "eat",
        "pray",
        "save",
        "chat",
    ] {
        assert!(names.contains(&json!(name)), "{name}");
    }
    // each name is one the seat takes: none is answered as unknown
    assert!(names.contains(&json!("explore")), "explore");
    let game = c.begin(3);
    // `explore` is of the comfort rules alone: games.rs runs it under them
    for name in names.iter().filter(|name| **name != "explore") {
        let turn = c.ok("command", json!({"game": game, "command": name}));
        let said = turn.to_string();
        assert!(!said.contains("unknown extended command"), "{name}: {said}");
        if turn["outcome"] == "saved" {
            continue;
        }
        if turn.get("ask").is_some() {
            c.ok("answer", json!({"game": game, "answers": [null]}));
        }
    }
}
