//! The MCP resources: the handbook's data (H1), the committed files of `web/handbook/data`,
//! and the list of the commands. Read-only and apart from the games.

use crate::rpc::INVALID_PARAMS;
use nethacked_agent::{command_for_name, EXPLORE_NAME};
use serde_json::{json, Value};

/// The older revisions' code for a `uri` that names no resource; 2026-07-28 has
/// [`INVALID_PARAMS`].
const RESOURCE_NOT_FOUND: i64 = -32002;

const COMMANDS: &str = "nethacked://commands.json";

const SCHEME: &str = "nethacked://handbook/";

/// A file's name, what it holds and its text.
struct File {
    name: &'static str,
    about: &'static str,
    text: &'static str,
}

macro_rules! file {
    ($name:literal, $about:literal) => {
        File {
            name: $name,
            about: $about,
            text: include_str!(concat!("../../../web/handbook/data/", $name)),
        }
    };
}

const FILES: &[File] = &[
    file!("items.json", "Every object type: its numbers and names."),
    file!(
        "monsters.json",
        "Every monster: its numbers, attacks and names."
    ),
    file!("artifacts.json", "Every artifact and its powers."),
    file!(
        "words.json",
        "The words, in English and Ukrainian, for the codes of the other files."
    ),
    file!(
        "ways.json",
        "Where the branches and special levels were seen, and what their files put on them."
    ),
    file!(
        "counts.json",
        "How often monsters and items turned up on generated levels, by depth."
    ),
];

/// Each command of the `command` tool, with C's description of it (`extcmdlist[]`).
fn commands() -> String {
    let named = |name: &str| command_for_name(name).is_some();
    let rows = nethacked_data::commands::EXT_COMMANDS
        .iter()
        .filter(|c| named(c.name))
        .map(|c| json!({ "name": c.name, "description": c.description }));
    let comfort = "walk to what you have not seen; only under rules that have it, \
                   as the comfort pack";
    let added = json!({ "name": EXPLORE_NAME, "description": comfort });
    json!(rows.chain([added]).collect::<Vec<_>>()).to_string()
}

fn entry(uri: &str, name: &str, about: &str, size: usize) -> Value {
    json!({
        "uri": uri,
        "name": name,
        "description": about,
        "mimeType": "application/json",
        "size": size,
    })
}

/// `resources/list`: all of them on one page.
pub(crate) fn list() -> Value {
    let files = FILES.iter().map(|f| {
        let uri = format!("{SCHEME}{}", f.name);
        entry(&uri, f.name, f.about, f.text.len())
    });
    let about = "The commands of the `command` tool: each name and what it does.";
    let own = entry(COMMANDS, "commands.json", about, commands().len());
    let all: Vec<Value> = std::iter::once(own).chain(files).collect();
    json!({ "resources": all })
}

/// `resources/read` of `params.uri`; `modern` is 2026-07-28, which has its own code for
/// an unknown one.
pub(crate) fn read(params: &Value, modern: bool) -> Result<Value, (i64, String)> {
    let uri = params.get("uri").and_then(Value::as_str).ok_or((
        INVALID_PARAMS,
        "resources/read requires params.uri".to_string(),
    ))?;
    let file = || {
        let named = uri.strip_prefix(SCHEME);
        let found = FILES.iter().find(|f| Some(f.name) == named);
        found.map(|f| f.text.to_string())
    };
    let missing = match modern {
        true => INVALID_PARAMS,
        false => RESOURCE_NOT_FOUND,
    };
    let text = match uri {
        COMMANDS => Some(commands()),
        _ => file(),
    };
    let text = text.ok_or_else(|| (missing, format!("Resource not found: {uri}")))?;
    Ok(json!({ "contents": [
        { "uri": uri, "mimeType": "application/json", "text": text }
    ] }))
}
