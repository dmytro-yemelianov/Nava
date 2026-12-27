//! The MCP tools that set options and reset the game with them.

use serde_json::{json, Value};

use nethacked_data::ruleset::{Ruleset, RulesetRef};

use crate::pettype::choose_new_game;
use crate::session::AgentSession;

/// The tool that sets an option by name.
pub(crate) fn set_option_tool() -> Value {
    json!({
        "name": "nethacked_set_option",
        "description": "Set an option of the game by name, as a line of NetHack's config file: 'autopickup', '!autopickup', 'pickup_types:$', 'time'. It holds for this game and for those the session is reset into. An option that C takes only at the start is refused here: give it in 'options' of a reset.",
        "inputSchema": {
            "type": "object",
            "properties": { "option": { "type": "string" } },
            "required": ["option"]
        }
    })
}

/// The `options` of a reset: config statements, kept for the resets after it.
pub(crate) fn options_schema() -> Value {
    json!({ "type": "array", "items": { "type": "string" } })
}

fn statements(args: &Value) -> Vec<String> {
    let given = args.get("options").and_then(Value::as_array);
    let strings = given.into_iter().flatten().filter_map(Value::as_str);
    strings.map(String::from).collect()
}

pub(crate) fn set_option(session: &mut AgentSession, args: &Value) -> Result<String, String> {
    let option = args.get("option").and_then(Value::as_str);
    let outcome = session.set_named_option(option.ok_or("no 'option'")?);
    match outcome.accepted {
        true => Ok(outcome.messages.join("\n")),
        // C refuses some without a word, such as one of the start in play
        false if outcome.messages.is_empty() => Err("refused".into()),
        false => Err(outcome.messages.join("\n")),
    }
}

/// A fresh default game with the options set by name; dev mode stays as it was.
pub(crate) fn reset_game(session: &mut AgentSession, args: &Value) -> Result<String, String> {
    let seed = args.get("seed").and_then(Value::as_u64).unwrap_or(42);
    let (start, named) = session.next_options(&statements(args))?;
    let config = Default::default();
    let next = AgentSession::new_with_options(seed, config, start)?;
    let mut next = next.replacing(session);
    next.take_named(named);
    *session = next;
    observed(session)
}

/// The game of the character asked for.
pub(crate) fn reset_with_character(
    session: &mut AgentSession,
    args: &Value,
) -> Result<String, String> {
    let seed = args.get("seed").and_then(Value::as_u64).unwrap_or(42);
    let name = args.get("name").and_then(Value::as_str).unwrap_or("Hero");
    let field = |k: &str| args.get(k).and_then(Value::as_str);
    let choice = choose_new_game(seed, Some(name), field)?;
    let (start, named) = session.next_options(&statements(args))?;
    let (rs, rref) = (Ruleset::vanilla(), RulesetRef::vanilla());
    let world = choice.newgame_with_options(rs, rref, start);
    let world = world.ok_or("the character could not be chosen")?;
    let mut next = AgentSession::new_with_world(world)?.replacing(session);
    next.take_named(named);
    *session = next;
    observed(session)
}

fn observed(session: &AgentSession) -> Result<String, String> {
    let obs = session.get_observation();
    Ok(serde_json::to_string_pretty(&obs).unwrap_or_default())
}
