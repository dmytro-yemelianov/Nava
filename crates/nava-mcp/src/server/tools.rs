//! The tools: what `tools/list` says of each, and the check of a call's arguments.

use serde_json::{json, Map, Value};

use super::schema::{self, list, of};

/// An input schema: the arguments `properties`, of which `required` must be given.
fn input(properties: Value, required: &[&str]) -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": required,
        "properties": properties,
    })
}

fn tool(name: &str, description: &str, input: Value, output: Value) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": input,
        "outputSchema": output,
    })
}

fn game_only(name: &str, description: &str, output: Value) -> Value {
    let taken = input(json!({ "game": of("string") }), &["game"]);
    tool(name, description, taken, output)
}

fn answers() -> Value {
    list(json!({ "type": ["string", "null"] }))
}

fn new_game() -> Value {
    let roles = nava_data::ROLES.iter().map(|r| r.name.to_lowercase()); // static-ok: no world yet
    let roles: Vec<String> = roles.chain(["random".into()]).collect();
    let one_of = |words: &[&str]| json!({ "type": "string", "enum": words });
    let properties = json!({
        "name": of("string"),
        "role": { "type": "string", "enum": roles },
        "race": one_of(&["human", "elf", "dwarf", "gnome", "orc", "random"]),
        "gender": one_of(&["male", "female", "random"]),
        "alignment": one_of(&["lawful", "neutral", "chaotic", "random"]),
        "pet": one_of(&["dog", "cat", "horse", "none", "random"]),
        "fruit": of("string"),
        "seed": of("integer"),
        "options": list(of("string")),
        "language": one_of(&["en", "uk"]),
        "pack": of("string"),
    });
    tool(
        "new_game",
        "Begin a game of Nava, a NetHack in Rust. Gives the game's id, the greeting and the first state. \
         `state.map` is two lines of column numbers (the tens over the units) and then each \
         row of the map that shows something, after its number y; a column's x is read \
         from the two lines above it. `state.things` has each monster, object, trap and \
         feature shown, `state.here` what is under the hero. `options` are lines of NetHack's config file (`!autopickup`); `pack` is the id of \
         an installed rule pack. The server turns C's option \
         `mention_walls` on, so that a blocked move says what blocks it; `!mention_walls` \
         turns it off.",
        input(properties, &[]),
        schema::turn(),
    )
}

fn command() -> Value {
    let properties = json!({
        "game": of("string"),
        "command": { "type": "string", "enum": schema::command_names() },
        "count": of("integer"),
        "menu": of("boolean"),
        "answers": answers(),
        "why": of("string"),
    });
    tool(
        "command",
        "Run one command of the player: C's name of it (`search`, `eat`, `pray`) or a \
         direction, which moves. `count` repeats it, `menu` is the `m` prefix. A question \
         it asks comes as `ask`; `answers` may answer it ahead, and `used` and `unused` say \
         what became of them. While a question is open no command runs; a window that only \
         shows (the inventory, the known spells) is left for the command, and `used` says so. \
         The turns in which \
         the hero cannot act pass within the call. In the reply `state.map` is \"same\" when \
         it has not changed, and `state.things` lists only what is new or changed since the \
         last reply, `state.gone` the squares where something is no longer shown: `observe` \
         gives all; after a change of level `things` is the whole of it and there is no `gone`. \
         `turns` says how many turns passed, when any did. After a movement `moved` tells \
         how far, and of a journey that ended short `short_of` and, when known, `why`. `explore` needs rules \
         that have it (the comfort pack): the hero walks by herself to what she has not seen, \
         and stops at a new danger, a thing, a place or a message that matters; when nothing \
         is left it names what bars the way. Under the same rules a `count` with a direction \
         pushes a boulder that many squares, and a journey takes the gold it ends on. The \
         resource commands.json says what each command does. `why` is for those who watch: at a \
         decision, not at every step, say in a sentence what you are about and why. It is \
         kept in the recording and changes nothing in the game.",
        input(properties, &["game", "command"]),
        schema::turn(),
    )
}

fn answer() -> Value {
    let properties = json!({ "game": of("string"), "answers": answers(), "why": of("string") });
    tool(
        "answer",
        "Answer the question the last reply asked, and those that follow. An answer is a \
         text, or null for Escape: a letter of the pack with an optional count (`b`, `5b`), \
         a direction (`east`), a square `x,y` or a key by which the cursor jumps (`>`, `_`, \
         `m`), a key of a yes-or-no question, a line of text, or the rows of a menu (`a,c`, \
         `2:5`). The state is given as `command` gives it: what changed. `why` is as in `command`.",
        input(properties, &["game", "answers"]),
        schema::turn(),
    )
}

fn look_and_set() -> [Value; 2] {
    let number = of("integer");
    let square = json!({ "game": of("string"), "x": number, "y": number });
    let option = json!({ "game": of("string"), "option": of("string") });
    [
        tool(
            "look_at",
            "What `;` says of the square. Takes no time.",
            input(square, &["game", "x", "y"]),
            schema::about(json!({ "x": number, "y": number, "what": of("string") })),
        ),
        tool(
            "set_option",
            "Set an option of the game, as a line of NetHack's config file (`autopickup`, \
             `!time`, `pickup_types:$`).",
            input(option, &["game", "option"]),
            schema::about(json!({ "messages": list(of("string")) })),
        ),
    ]
}

fn dev_tools() -> [Value; 2] {
    let number = of("integer");
    let scene = json!({ "game": of("string"), "stage": of("object") });
    let square = json!({ "game": of("string"), "x": number, "y": number });
    [
        tool(
            "stage",
            "Dev mode: set up a scene in the game.",
            input(scene, &["game", "stage"]),
            schema::turn(),
        ),
        tool(
            "inspect_tile",
            "Dev mode: a square as the engine has it, whatever the hero knows.",
            input(square, &["game", "x", "y"]),
            schema::inspection(),
        ),
    ]
}

fn branch_game() -> Value {
    let properties = json!({ "game": of("string"), "turn": of("integer") });
    tool(
        "branch_game",
        "Begin a new game that is the game up to `turn`; the old one stays as it is. The new \
         one is a branch: its score does not go into the record, and it takes and leaves no \
         bones.",
        input(properties, &["game", "turn"]),
        schema::turn(),
    )
}

/// The tools of the server; dev mode has two more.
pub(crate) fn all(dev: bool) -> Vec<Value> {
    let [look_at, set_option] = look_and_set();
    let mut tools = vec![
        new_game(),
        command(),
        answer(),
        game_only(
            "observe",
            "The whole state again, the map and every thing, with the open question. Takes \
             no time.",
            schema::turn(),
        ),
        look_at,
        game_only(
            "inventory",
            "The rows of the pack, as `i` shows them.",
            schema::inventory(),
        ),
        game_only(
            "discoveries",
            "The rows of `\\`: the types of objects the hero has discovered.",
            schema::discoveries(),
        ),
        game_only(
            "messages",
            "The last messages of the game, as `^P` recalls them.",
            schema::about(json!({ "messages": list(of("string")) })),
        ),
        set_option,
        branch_game(),
        tool(
            "list_games",
            "Each game's id, name, role, turn, place, pack and whether it is over or a branch.",
            input(json!({}), &[]),
            schema::games(),
        ),
    ];
    if dev {
        tools.extend(dev_tools());
    }
    tools
}

/// Whether `value` is of the type `schema` says, its items too.
fn fits(schema: &Value, value: &Value) -> bool {
    let is = |kind: &Value| match kind.as_str() {
        Some("string") => value.is_string(),
        Some("integer") => value.is_u64(),
        Some("boolean") => value.is_boolean(),
        Some("object") => value.is_object(),
        Some("array") => value.is_array(),
        Some("null") => value.is_null(),
        _ => false,
    };
    let typed = match schema["type"].as_array() {
        Some(kinds) => kinds.iter().any(is),
        None => is(&schema["type"]),
    };
    let items = value.as_array().into_iter().flatten();
    typed && { items }.all(|item| fits(&schema["items"], item))
}

/// Refuses an argument the tool `name` does not have, one of the wrong type and a missing
/// one. What a text may say is for the game to judge.
pub(crate) fn check(name: &str, args: &Map<String, Value>) -> Result<(), String> {
    let tools = all(true);
    let tool = tools.iter().find(|t| t["name"] == name);
    let schema = tool.map(|t| &t["inputSchema"]).ok_or("Unknown tool")?;
    for (given, value) in args {
        let Some(wanted) = schema["properties"].get(given) else {
            return Err(format!("`{name}` has no argument `{given}`."));
        };
        if !fits(wanted, value) {
            let kind = wanted["type"].to_string().replace('"', "");
            return Err(format!(
                "The argument `{given}` of `{name}` must be: {kind}."
            ));
        }
    }
    let required = schema["required"].as_array().into_iter().flatten();
    let mut missing = required.filter_map(Value::as_str);
    match missing.find(|field| !args.contains_key(*field)) {
        Some(field) => Err(format!("`{name}` needs the argument `{field}`.")),
        None => Ok(()),
    }
}
