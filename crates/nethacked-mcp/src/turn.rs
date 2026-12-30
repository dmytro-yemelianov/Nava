//! The reply of a turn, as JSON.

use nethacked_agent::{Status, Thing};
use serde::Serialize;

use crate::tape::BranchOf;

/// What a call came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    /// The call ran; nothing is open.
    Done,
    /// A question is open: see [`Turn::ask`].
    Ask,
    /// The call was not taken; the messages say why, where there is something to say.
    Refused,
    /// The game is saved and closed.
    Saved,
    /// The game is over: see [`Turn::end`].
    Ended,
}

/// A window the game showed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Window {
    /// How many of the turn's messages were said before it.
    pub after: usize,
    /// Empty when the window has none.
    pub title: String,
    pub lines: Vec<String>,
}

/// How to answer the open question. An answer is a text, or `null` for Escape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AskKind {
    /// A letter of the pack, with a count before it if wanted: `b`, `5b`.
    Item,
    /// A direction by name (`east`, `up`, `self`) or by key.
    Direction,
    /// A square of the map, `x,y`.
    Position,
    /// One key of a yes-or-no question.
    YesNo,
    /// A line of text.
    Text,
    /// One row of a menu, by its key or number.
    Menu,
    /// Any rows of a menu, by their keys or numbers, `a,c`; `2:5` is five of row 2.
    MenuAny,
}

/// One answer the question offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Choice {
    /// What to answer for it; none for a heading of a menu.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
    /// The row is picked already: an answer to the menu holds every row that stays picked.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub ticked: bool,
}

/// The open question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ask {
    pub text: String,
    pub kind: AskKind,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<Choice>,
}

/// A square of the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Square {
    pub x: usize,
    pub y: usize,
}

/// What the hero knows of where she is.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct State {
    pub turn: u64,
    pub status: Status,
    pub hero: Square,
    /// The 21 rows of the map.
    pub map: Vec<String>,
    /// Each monster, object, trap and feature that the map shows.
    pub things: Vec<Thing>,
}

/// How the game ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct End {
    pub how: String,
    pub points: i64,
    /// The stone and the score list.
    pub lines: Vec<String>,
}

impl Turn {
    /// Puts `windows` and `messages`, said before this turn's, in front of them.
    pub fn put_first(&mut self, windows: Vec<Window>, messages: Vec<String>) {
        for window in &mut self.windows {
            window.after += messages.len();
        }
        self.windows.splice(0..0, windows);
        self.messages.splice(0..0, messages);
    }
}

/// The reply to a new game, a command, an answer and a look at the state.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Turn {
    /// The id of the game.
    pub game: String,
    pub outcome: Outcome,
    /// The lines said, in order.
    pub messages: Vec<String>,
    pub windows: Vec<Window>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ask: Option<Ask>,
    pub state: State,
    /// Only once the game is over.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<End>,
    /// Only in the reply of `branch_game`: the game it was made from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<BranchOf>,
}
