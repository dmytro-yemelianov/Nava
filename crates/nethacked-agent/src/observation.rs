//! Structured observation payloads for LLMs and AI agents.

use nethacked_data::texts;
use nethacked_i18n::{words, Locale};
use nethacked_sim::{Coord, GameEvent, Tile};
use serde::{Deserialize, Serialize};

/// Observation of a visible actor for an LLM agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActorObservation {
    pub name: String,
    pub coord: Coord,
    pub hp: u32,
    pub max_hp: u32,
    pub is_player: bool,
}

/// Comprehensive, structured state observation delivered to an agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameObservation {
    pub turn: u64,
    /// The number C shows for the level (`dunlev` in the Quest, else
    /// `depth`; negative in the endgame).
    pub depth: i32,
    pub player_coord: Coord,
    pub player_hp: u32,
    pub player_max_hp: u32,
    pub player_ac: i32,
    pub player_nutrition: i32,
    pub player_pw: u32,
    pub player_max_pw: u32,
    pub player_gold: u32,
    pub visible_actors: Vec<ActorObservation>,
    pub ascii_map: String,
    pub last_events: Vec<GameEvent>,
    pub is_game_over: bool,
    /// The pages of the last step, which C shows in a window (`^X`, `#conduct`,
    /// a novel's passage): each its title, if it has one, and its lines.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pages: Vec<Vec<String>>,
    /// For each page, how many of the step's lines are said before its window.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub page_after: Vec<usize>,
    /// The numbers of lines of the step after which the game waits at `--More--`, though
    /// the top line has room (a `MSGTYPE` of `stop`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stop_after: Vec<usize>,
    /// The question the engine waits on; answer it with the `answer` action.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question: Option<Box<nethacked_sim::question::QuestionView>>,
}

/// The lines of a file of texts (C `display_file`): this game's own words, or C's file.
fn file_lines(name: &str, locale: Locale) -> Vec<String> {
    match words::help_text(name, locale) {
        Some(ours) => ours.lines().map(str::to_string).collect(),
        None => {
            let theirs = texts::help_text(name).unwrap_or_default();
            let mut lines: Vec<String> = theirs.iter().map(|line| line.to_string()).collect();
            if locale == Locale::Uk {
                let note = words::Words::HelpHeading.say("This text is only in English.", locale);
                lines.insert(0, note.to_string());
            }
            lines
        }
    }
}

/// The pages of a step's events, the files it shows among them.
pub fn pages_of(events: &[GameEvent], locale: Locale) -> Vec<Vec<String>> {
    let page = |e: &GameEvent| match e {
        GameEvent::Page { title, lines } => {
            let head = (!title.is_empty()).then(|| title.clone());
            Some(head.into_iter().chain(lines.iter().cloned()).collect())
        }
        GameEvent::ShowFile { name } => Some(file_lines(name, locale)),
        _ => None,
    };
    events.iter().filter_map(page).collect()
}

/// Detailed inspection of a specific tile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TileInspection {
    pub coord: Coord,
    pub tile: Tile,
    pub is_passable: bool,
    pub is_transparent: bool,
    pub occupant: Option<ActorObservation>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_untitled_page_keeps_its_blank_lines_whatever_follows_it() {
        let lines = vec!["one".to_string(), String::new(), "two".to_string()];
        let title = String::new();
        let events = [
            GameEvent::Page {
                title,
                lines: lines.clone(),
            },
            GameEvent::LogMessage {
                text: "after".into(),
            },
        ];
        assert_eq!(pages_of(&events, Locale::En), vec![lines]);
    }
}
