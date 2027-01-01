//! What is shown of a game after one call.

use std::io::{Read, Write};

use flate2::{read::DeflateDecoder, write::DeflateEncoder, Compression};
use nava_agent::scene::SceneTracker;
use nava_agent::{command_for_name, command_help, AgentSession, Screen};
use nava_mcp::{Call, Turn};
use nava_scene::Scene;
use nava_types::Locale;

use crate::words::way;

/// The columns the status is packed at, those of the map.
const COLUMNS: usize = 80;
/// The lines of a window that are told among the messages.
const WINDOW_LINES: usize = 8;

/// A moment of the game. The map and the scene are kept packed: a game has thousands.
pub struct Frame {
    pub turn: u64,
    /// The call as it is told: the command, its count and its answers. None at the start.
    pub deed: Option<String>,
    /// What the command does, in the game's language.
    pub help: String,
    pub why: Option<String>,
    pub said: Vec<String>,
    pub ask: Option<String>,
    pub status: Vec<String>,
    pub over: bool,
    packed: Vec<u8>,
}

/// The name of the call with its count and answers: `drop: a`, `search x10`.
pub fn told(call: &Call) -> String {
    let mut text = match call.count {
        Some(n) => format!("{} x{n}", call.name),
        None => call.name.clone(),
    };
    if !call.answers.is_empty() {
        let each = call.answers.iter().map(|a| a.as_deref().unwrap_or("Esc"));
        text.push_str(": ");
        text.push_str(&each.collect::<Vec<_>>().join(", "));
    }
    text
}

fn help(call: &Call, locale: Locale) -> String {
    if let Some(way) = way(&call.name, locale) {
        return way.into();
    }
    let command = command_for_name(&call.name);
    command.map_or_else(String::new, |c| command_help(&c, locale))
}

/// The messages of a turn and the first lines of its windows.
fn said(turn: &Turn) -> Vec<String> {
    let mut lines = turn.messages.clone();
    for window in &turn.windows {
        let title = Some(&window.title).filter(|t| !t.is_empty());
        let shown = title.into_iter().chain(&window.lines);
        lines.extend(shown.take(WINDOW_LINES).cloned());
    }
    lines
}

impl Frame {
    /// The moment the session is at, after `call` came to `turn`.
    pub fn of(
        session: &AgentSession,
        scenes: &mut SceneTracker,
        call: Option<&Call>,
        turn: Option<&Turn>,
    ) -> Self {
        let view = session.view();
        let locale = view.locale();
        let status = session.screen_status(COLUMNS, true, true).lines;
        let scene = scenes.translate_session(session, &[], &status);
        Self {
            turn: view.turn(),
            deed: call.map(told),
            help: call.map_or_else(String::new, |c| help(c, locale)),
            why: call.and_then(|c| c.why.clone()),
            said: turn.map(said).unwrap_or_default(),
            ask: turn.and_then(|t| t.ask.as_ref()).map(|a| a.text.clone()),
            status,
            over: view.game_over(),
            packed: pack(&view.map(), &scene),
        }
    }

    /// The map and the scene.
    pub fn open(&self) -> Option<(Screen, Scene)> {
        let mut text = Vec::new();
        DeflateDecoder::new(&self.packed[..])
            .read_to_end(&mut text)
            .ok()?;
        serde_json::from_slice(&text).ok()
    }

    /// A moment of which nothing is known but these.
    #[cfg(test)]
    pub fn bare(turn: u64, why: Option<&str>) -> Self {
        Self {
            turn,
            deed: None,
            help: String::new(),
            why: why.map(str::to_string),
            said: Vec::new(),
            ask: None,
            status: Vec::new(),
            over: false,
            packed: Vec::new(),
        }
    }
}

fn pack(map: &Screen, scene: &Scene) -> Vec<u8> {
    let text = serde_json::to_vec(&(map, scene)).unwrap_or_default();
    let mut packer = DeflateEncoder::new(Vec::new(), Compression::fast());
    // to memory: it cannot fail
    let _ = packer.write_all(&text);
    packer.finish().unwrap_or_default()
}
