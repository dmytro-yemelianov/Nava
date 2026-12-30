//! The JSON Schemas of the tools' replies.

use nethacked_agent::command_for_name;
use serde_json::{json, Value};

/// An object with these properties and no others; `optional` names those that may be left
/// out.
pub(crate) fn object(properties: Value, optional: &[&str]) -> Value {
    let required: Vec<&String> = (properties.as_object().into_iter())
        .flat_map(|p| p.keys())
        .filter(|name| !optional.contains(&name.as_str()))
        .collect();
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": required,
        "properties": properties,
    })
}

pub(crate) fn of(kind: &str) -> Value {
    json!({ "type": kind })
}

pub(crate) fn list(items: Value) -> Value {
    json!({ "type": "array", "items": items })
}

/// A value of the type `kind`, or `null`.
pub(crate) fn or_null(kind: &str) -> Value {
    json!({ "type": [kind, "null"] })
}

/// Every name the `command` tool runs: C's names and the eight directions.
pub(crate) fn command_names() -> Vec<String> {
    let named = |name: &str| command_for_name(name).is_some();
    let table = nethacked_data::commands::EXT_COMMANDS
        .iter()
        .map(|c| c.name);
    let mut names: Vec<String> = table.filter(|n| named(n)).map(String::from).collect();
    let ways = [
        "north",
        "northeast",
        "east",
        "southeast",
        "south",
        "southwest",
        "west",
        "northwest",
    ];
    names.extend(ways.map(String::from));
    // of the comfort rules alone: the tool's description says so
    names.push(nethacked_agent::EXPLORE_NAME.to_string());
    names
}

fn status() -> Value {
    let (text, number) = (of("string"), of("integer"));
    let each = ["St", "Dx", "Co", "In", "Wi", "Ch"].map(|name| (name.to_string(), of("string")));
    let attrs = object(Value::Object(each.into_iter().collect()), &[]);
    let hp_bar = object(json!({ "percent": number, "critical": of("boolean") }), &[]);
    let left_out = ["hd", "weapon", "armor", "terrain", "version", "hp_bar"];
    object(
        json!({
            "title": text, "attrs": attrs, "align": text, "dlvl": text, "gold": number,
            "hp": number, "hpmax": number, "pw": number, "pwmax": number, "ac": number,
            "xl": number, "hd": number, "exp": number, "turn": number, "hunger": text,
            "encumbrance": text, "conditions": list(of("string")), "weapon": text,
            "armor": text, "terrain": text, "version": text, "hp_bar": hp_bar,
        }),
        &left_out,
    )
}

fn state() -> Value {
    let number = of("integer");
    let square = object(json!({ "x": number, "y": number }), &[]);
    let thing = object(
        json!({
            "x": number, "y": number, "ch": of("string"), "what": of("string"),
            "remembered": of("boolean"),
        }),
        &[],
    );
    let gone = list(square.clone());
    let map = json!({ "type": ["array", "string"], "items": of("string") });
    object(
        json!({
            "turn": number, "status": status(), "hero": square, "here": list(of("string")),
            "map": map, "things": list(thing), "gone": gone,
        }),
        &["here", "gone"],
    )
}

fn ask() -> Value {
    let choice = object(
        json!({ "key": of("string"), "text": of("string"), "ticked": of("boolean") }),
        &["key", "text", "ticked"],
    );
    let kinds = [
        "item",
        "direction",
        "position",
        "yes_no",
        "text",
        "menu",
        "menu_any",
    ];
    object(
        json!({
            "text": of("string"),
            "kind": { "type": "string", "enum": kinds },
            "choices": list(choice),
        }),
        &["choices"],
    )
}

fn branch() -> Value {
    object(json!({ "game": of("string"), "turn": of("integer") }), &[])
}

/// The reply of a turn.
pub(crate) fn turn() -> Value {
    let outcomes = ["done", "ask", "refused", "saved", "ended"];
    let window = object(
        json!({ "after": of("integer"), "title": of("string"), "lines": list(of("string")) }),
        &[],
    );
    let end = object(
        json!({ "how": of("string"), "points": of("integer"), "lines": list(of("string")) }),
        &[],
    );
    let used = object(
        json!({ "question": of("string"), "answer": or_null("string") }),
        &[],
    );
    let moved = object(
        json!({ "squares": of("integer"), "short_of": of("string"), "why": of("string") }),
        &["short_of", "why"],
    );
    let placed = object(
        json!({ "message": of("string"), "x": of("integer"), "y": of("integer") }),
        &[],
    );
    object(
        json!({
            "game": of("string"),
            "outcome": { "type": "string", "enum": outcomes },
            "messages": list(of("string")),
            "windows": list(window),
            "ask": ask(),
            "used": list(used),
            "unused": list(or_null("string")),
            "turns": of("integer"),
            "moved": moved,
            "at": list(placed),
            "state": state(),
            "end": end,
            "branch": branch(),
        }),
        &[
            "ask", "used", "unused", "turns", "moved", "at", "end", "branch",
        ],
    )
}

/// A reply about one game: its id and `more`.
pub(crate) fn about(mut more: Value) -> Value {
    if let Some(more) = more.as_object_mut() {
        more.insert("game".into(), of("string"));
    }
    object(more, &[])
}

pub(crate) fn inventory() -> Value {
    let text = or_null("string");
    let row = object(
        json!({
            "letter": text, "text": of("string"), "heading": of("boolean"), "glyph": text,
            "color": of("integer"), "class": text, "buc": text,
            "enchantment": or_null("integer"), "charges": or_null("integer"),
        }),
        &[],
    );
    about(json!({ "rows": list(row) }))
}

pub(crate) fn discoveries() -> Value {
    let row = object(json!({ "kind": of("string"), "text": of("string") }), &[]);
    about(json!({ "rows": list(row) }))
}

pub(crate) fn games() -> Value {
    let game = object(
        json!({
            "game": of("string"), "name": of("string"), "role": of("string"),
            "turn": of("integer"), "place": of("string"), "pack": or_null("string"),
            "over": of("boolean"), "broken": of("boolean"), "branch": branch(),
        }),
        &[
            "name", "role", "turn", "place", "pack", "over", "broken", "branch",
        ],
    );
    object(json!({ "games": list(game) }), &[])
}

/// Dev mode: a square as the engine has it.
pub(crate) fn inspection() -> Value {
    about(json!({ "tile": of("object") }))
}
