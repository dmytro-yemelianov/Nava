//! The command API for the browser: `AgentSession::command` and the key map,
//! as JSON. The page holds no key table and no game text.

use nethacked_agent::PadKey;
use nethacked_agent::{
    command_for_key, command_for_name, command_help, default_keymap, unknown_command_text,
    ActionArgs, AgentSession, Answer, CellKind, Command, Reply,
};
use nethacked_types::{Coord, Locale};
use wasm_bindgen::prelude::*;

use crate::WasmGameSession;

/// Actions whose argument is an inventory/spell index or amount.
pub(crate) const INDEX_ACTIONS: &[&str] = &[
    "drop",
    "wield",
    "wear",
    "remove",
    "takeoff",
    "quiver",
    "eat",
    "quaff",
    "read",
    "rub",
    "apply",
    "light",
    "sacrifice",
    "cast_ask",
    "cast_at",
    "break_wand",
];
/// Actions whose argument is a direction.
const DIRECTION_ACTIONS: &[&str] = &[
    "chat",
    "run",
    "rush",
    "move",
    "cast",
    "zap",
    "fire",
    "kick",
    "open_door",
    "close_door",
    "untrap",
    "showtrap",
];
/// Actions whose argument is free text. M3's take their item and the rest in
/// one string (`wieldcount` "2 5", `throw` "2 east"; see `parse_action`);
/// `quivercount` "2 5" or "2 <token JSON>" adds the item after the count;
/// `wieldhands`, `quiverempty`, `swap` and `twoweapon` take none.
const TEXT_ACTIONS: &[&str] = &[
    "wish",
    "stage",
    "answer",
    "engrave",
    "dip",
    "puton",
    "takeoffall",
    "wieldcount",
    "quivercount",
    "throw",
    "enhance",
    "drop_count",
    "pickup_some",
    "call_type",
    "name_item",
    "call_floor",
    "rename_discovery",
    "adjust",
];

/// Map a raw string argument onto the shared [`ActionArgs`] fields for `action`.
pub(crate) fn action_args_for(
    action: &str,
    arg: Option<String>,
    player: Option<Coord>,
    target: Option<(usize, usize)>,
) -> ActionArgs {
    let a = action.trim().to_lowercase();
    let mut args = ActionArgs {
        player,
        target,
        ..ActionArgs::default()
    };
    if a == "engrave_with" {
        // one string, the item then what to write: "2 Elbereth"; without the
        // text the engine asks for it
        let arg = arg.unwrap_or_default();
        let (item, text) = match arg.split_once(' ') {
            Some((item, text)) => (item, Some(text.to_string())),
            None => (arg.as_str(), None),
        };
        args.index = item.parse().ok();
        args.text = text;
    } else if INDEX_ACTIONS.contains(&a.as_str()) {
        args.index = arg.and_then(|s| s.trim().parse::<usize>().ok());
    } else if DIRECTION_ACTIONS.contains(&a.as_str()) {
        args.direction = arg;
    } else if TEXT_ACTIONS.contains(&a.as_str()) {
        args.text = arg;
    }
    args
}

fn error_json(msg: impl std::fmt::Display) -> String {
    serde_json::json!({ "error": msg.to_string() }).to_string()
}

/// The top-line pages of a reply: those said before each of its windows, and
/// those after the last (all of them when it has none).
fn pages_of(
    session: &AgentSession,
    reply: &Reply,
    width: usize,
) -> (Vec<Vec<String>>, Vec<String>) {
    let pack = |lines: &[String]| session.pack_shown(lines, width);
    match reply {
        Reply::Done {
            messages,
            observation,
            ..
        } => {
            let mut from = 0;
            let before = observation.page_after.iter().map(|&to| {
                let mut lines = pack(&messages[from..to]);
                // the window waits itself
                lines.pop_if(|line| line.is_empty());
                from = to;
                lines
            });
            let before = before.collect();
            (before, pack(&messages[from..]))
        }
        Reply::Refused { message } if !message.is_empty() => {
            (Vec::new(), pack(std::slice::from_ref(message)))
        }
        Reply::Ask(_) | Reply::Saved { .. } | Reply::Ended(_) | Reply::Refused { .. } => {
            (Vec::new(), Vec::new())
        }
    }
}

impl WasmGameSession {
    fn reply_json(&self, reply: &Reply, width: u32) -> String {
        let (before, pages) = pages_of(&self.session, reply, width as usize);
        serde_json::json!({ "reply": reply, "before": before, "pages": pages }).to_string()
    }
}

#[wasm_bindgen]
impl WasmGameSession {
    /// Run a command with its answers:
    /// `{"reply": <Reply>, "before": [[..]], "pages": [..]}`.
    /// `command` is the JSON of `Command`, `answers` a JSON array of `Answer`.
    pub fn command_json(&mut self, command: &str, answers: &str, width: u32) -> String {
        let cmd: Command = match serde_json::from_str(command) {
            Ok(c) => c,
            Err(e) => return error_json(format!("bad command: {e}")),
        };
        let answers: Vec<Answer> = match serde_json::from_str(answers) {
            Ok(a) => a,
            Err(e) => return error_json(format!("bad answers: {e}")),
        };
        let reply = self.session.command(cmd, &answers);
        self.reply_json(&reply, width)
    }

    /// The command that the rest of its count runs once more, as JSON, or `null`.
    #[wasm_bindgen(js_name = takeClientAgain)]
    pub fn take_client_again(&mut self) -> String {
        serde_json::to_string(&self.session.take_client_again()).unwrap_or_else(|_| "null".into())
    }

    /// A click on the map square (`x`, `y`) as `{"command", "answers"}` (C `domouseaction`);
    /// `null` outside the map.
    #[wasm_bindgen(js_name = clickJson)]
    pub fn click_json(&mut self, x: u32, y: u32) -> String {
        let at = nethacked_types::Coord::new(x as usize, y as usize);
        let click = at.map(|at| self.session.click_command(at));
        let json = click.map(|(c, a)| serde_json::json!({ "command": c, "answers": a }));
        serde_json::to_string(&json).unwrap_or_else(|_| "null".into())
    }

    /// Space, in the form of [`Self::command_json`]: a wait with `rest_on_space` on, else
    /// no command (C `rest_on_space`).
    #[wasm_bindgen(js_name = spaceKey)]
    pub fn space_key(&mut self, width: u32) -> String {
        let reply = self.session.space_key();
        self.reply_json(&reply, width)
    }

    /// A key bound to nothing (`label`: as C shows it), in the form of [`Self::command_json`].
    #[wasm_bindgen(js_name = unknownKey)]
    pub fn unknown_key(&mut self, label: &str, width: u32) -> String {
        let reply = self.session.unknown_key(label);
        self.reply_json(&reply, width)
    }

    /// Backspace or Delete while a count is typed, in the form of [`Self::command_json`];
    /// `null`: no count, so the key is a command.
    #[wasm_bindgen(js_name = eraseCount)]
    pub fn erase_count(&mut self, key: &str, width: u32) -> String {
        let erased = key.chars().next().and_then(|c| self.session.erase_count(c));
        erased.map_or_else(|| "null".into(), |reply| self.reply_json(&reply, width))
    }

    /// Escape at the top level: no count, no `m`, nothing for `^A`.
    #[wasm_bindgen(js_name = escapeKey)]
    pub fn escape_key(&mut self) {
        self.session.escape_key();
    }

    /// `command`, which the page runs itself, is what `^A` repeats.
    #[wasm_bindgen(js_name = recordCommand)]
    pub fn record_command(&mut self, command: &str) {
        if let Ok(command) = serde_json::from_str::<Command>(command) {
            self.session.record_command(&command, &[]);
        }
    }

    /// Whether `^A` would run `^P`.
    #[wasm_bindgen(js_name = repeatsPrevmsg)]
    pub fn repeats_prevmsg(&self) -> bool {
        self.session.repeats_prevmsg()
    }

    /// The question the engine waits on, as JSON (`QuestionView`), or `null`.
    #[wasm_bindgen(js_name = pendingQuestionJson)]
    pub fn pending_question_json(&self) -> String {
        serde_json::to_string(&self.session.pending_question()).unwrap_or_else(|_| "null".into())
    }

    /// Lines packed into top-line pages of `width`, `--More--` on all but the
    /// last (C `update_topl`); `lines` is a JSON array of strings.
    #[wasm_bindgen(js_name = packJson)]
    pub fn pack_json(&self, lines: &str, width: u32) -> String {
        let lines: Vec<String> = serde_json::from_str(lines).unwrap_or_default();
        serde_json::to_string(&self.session.pack_shown(&lines, width as usize)).unwrap_or_default()
    }

    /// The pages of `rest`, a JSON list, still shown after an escape at
    /// `--More--`.
    #[wasm_bindgen(js_name = afterEscapeJson)]
    pub fn after_escape_json(&self, rest: &str) -> String {
        let rest: Vec<String> = serde_json::from_str(rest).unwrap_or_default();
        serde_json::to_string(&self.session.after_escape(&rest)).unwrap_or_default()
    }

    /// The key of the default map that does what `key` does under `number_pad`; `""`:
    /// nothing to do yet (the count prefix); `null`: the key is bound to nothing.
    /// The `#` line opens: the count that `n` began is over.
    #[wasm_bindgen(js_name = endCountMode)]
    pub fn end_count_mode(&mut self) {
        self.session.end_count_mode();
    }

    #[wasm_bindgen(js_name = padKey)]
    pub fn pad_key_json(&mut self, key: &str, command: bool) -> String {
        let mut chars = key.chars();
        let typed = match (chars.next(), chars.next()) {
            (Some(c), None) => self.session.pad_key(c, command),
            _ => return serde_json::to_string(key).unwrap_or_default(),
        };
        let typed = match typed {
            PadKey::Key(c) => Some(c.to_string()),
            PadKey::Taken => Some(String::new()),
            PadKey::Unbound => None,
        };
        serde_json::to_string(&typed).unwrap_or_default()
    }

    /// The permanent inventory window, `null` when there is none.
    #[wasm_bindgen(js_name = standingJson)]
    pub fn standing_json(&self) -> String {
        serde_json::to_string(&self.session.standing()).unwrap_or_default()
    }

    /// C's two lines for a window with no room; `perm_invent` goes off.
    #[wasm_bindgen(js_name = refuseStandingJson)]
    pub fn refuse_standing_json(&mut self, needs: &str, yours: &str) -> String {
        serde_json::to_string(&self.session.refuse_standing(needs, yours)).unwrap_or_default()
    }

    /// The `^P` ring, oldest first.
    pub fn messages_json(&self) -> String {
        serde_json::to_string(&self.session.messages()).unwrap_or_default()
    }

    /// The screen as 21 rows of 80 `[ch, kind, color, pet]` cells (C
    /// `display.c`); `pet` marks what the page highlights: a pet with C's
    /// `hilite_pet`, a pile with `hilite_pile`.
    pub fn screen_json(&self) -> String {
        let rows: Vec<Vec<(String, CellKind, u8, bool)>> = self
            .session
            .drawn_screen()
            .rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|c| (c.ch.to_string(), c.kind, c.color, c.pet))
                    .collect()
            })
            .collect();
        serde_json::to_string(&rows).unwrap_or_default()
    }

    /// What the last step drew over the map for a moment, as the agent
    /// crate's `ScreenEffect` list: a ray's squares in flight order, each
    /// `[x, y]` with a cell as in `screen_json`.
    pub fn effects_json(&self) -> String {
        serde_json::to_string(&self.session.effects()).unwrap_or_default()
    }

    /// What C says of a command named after `#` while `m` is pending, or nothing.
    #[wasm_bindgen(js_name = typedByName)]
    pub fn typed_by_name(&mut self, command: &str) -> Option<String> {
        let cmd = serde_json::from_str(command).ok()?;
        self.session.typed_by_name(&cmd)
    }

    /// The lines of the window of `?` at a direction (C `help_dir`).
    #[wasm_bindgen(js_name = directionHelpJson)]
    pub fn direction_help_json(&self) -> String {
        serde_json::to_string(&self.session.direction_help()).unwrap_or_default()
    }

    /// The line for the square under the cursor of a position question; it draws nothing.
    pub fn farlook(&self, x: u32, y: u32) -> String {
        match nethacked_types::Coord::new(x as usize, y as usize) {
            Some(at) => self.session.farlook(at),
            None => String::new(),
        }
    }

    /// The carried items, lettered.
    pub fn inventory_json(&self) -> String {
        serde_json::to_string(&self.session.inventory()).unwrap_or_default()
    }
}

/// The default key map as `{"z":"zap", "\u0010":"prevmsg", ...}`: a key to
/// the JSON of its `Command` (C `cmd.c` bindings).
#[wasm_bindgen]
pub fn keymap_json() -> String {
    let map: serde_json::Map<String, serde_json::Value> = default_keymap()
        .into_iter()
        .filter_map(|(k, c)| Some((k.to_string(), serde_json::to_value(c).ok()?)))
        .collect();
    serde_json::Value::Object(map).to_string()
}

/// The `Command` a key is bound to as JSON, count digits included (C `parse`
/// and `get_count`), or `null` when the key is bound to nothing.
#[wasm_bindgen(js_name = commandForKey)]
pub fn command_for_key_json(key: &str) -> String {
    let mut chars = key.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => key_json(command_for_key(c)),
        _ => "null".into(),
    }
}

fn key_json(cmd: Option<Command>) -> String {
    cmd.map_or("null".into(), |cmd| {
        serde_json::to_string(&cmd).unwrap_or_default()
    })
}

/// What a key answers at a direction prompt (C `getdir`): `["West", -1, 0]`,
/// or `null` when the key is no direction. `.` and `s` give `["None", 0, 0]`.
#[wasm_bindgen(js_name = directionForKey)]
pub fn direction_for_key_json(key: &str) -> String {
    let dir = key
        .chars()
        .next()
        .filter(|_| key.chars().count() == 1)
        .and_then(nethacked_agent::direction_for_key);
    match dir {
        Some(d) => {
            let (dx, dy) = d.delta();
            serde_json::json!([d, dx, dy]).to_string()
        }
        None => "null".into(),
    }
}

/// The `Command` of a C command name as JSON, or `{"Unknown": <engine text>}`.
#[wasm_bindgen]
pub fn command_for_name_json(name: &str, locale: &str) -> String {
    name_json(command_for_name(name.trim()), name, locale)
}

fn name_json(cmd: Option<Command>, name: &str, locale: &str) -> String {
    match cmd {
        Some(cmd) => serde_json::to_string(&cmd).unwrap_or_default(),
        None => serde_json::json!({
            "Unknown": unknown_command_text(name.trim(), Locale::parse(locale))
        })
        .to_string(),
    }
}

/// `[[key, text], ...]`: C's description of every bound key, localized.
#[wasm_bindgen]
pub fn help_json(locale: &str) -> String {
    keys_help(default_keymap(), locale)
}

fn keys_help(keys: Vec<(char, Command)>, locale: &str) -> String {
    let locale = Locale::parse(locale);
    let rows: Vec<(String, String)> = keys
        .into_iter()
        .map(|(k, c)| (k.to_string(), command_help(&c, locale)))
        .collect();
    serde_json::to_string(&rows).unwrap_or_default()
}

/// The three above under the rules of this game, which may add a command to C's.
#[wasm_bindgen]
impl WasmGameSession {
    #[wasm_bindgen(js_name = keyCommand)]
    pub fn key_command(&self, key: &str) -> String {
        let mut chars = key.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) => key_json(self.session.command_for_key(c)),
            _ => "null".into(),
        }
    }

    #[wasm_bindgen(js_name = namedCommand)]
    pub fn named_command(&self, name: &str, locale: &str) -> String {
        name_json(self.session.command_for_name(name.trim()), name, locale)
    }

    #[wasm_bindgen(js_name = keysHelpJson)]
    pub fn keys_help_json(&self, locale: &str) -> String {
        keys_help(self.session.keymap(), locale)
    }
}

#[cfg(test)]
mod tests;
