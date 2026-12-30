//! The reply of a turn, as JSON.

use nethacked_agent::{Status, Thing};
use serde::{Serialize, Serializer};
use serde_json::json;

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
    /// A square of the map, `x,y`, or a key by which C's cursor jumps: `<`, `>`, `_`, `m`,
    /// `o`, `d` and the other symbols of the map.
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
    #[serde(serialize_with = "named_attrs")]
    pub status: Status,
    pub hero: Square,
    /// What `:` would say lies or stands under the hero; empty when nothing does.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub here: Vec<String>,
    /// The 21 rows of the map.
    pub map: Vec<String>,
    /// Each monster, object, trap and feature that the map shows.
    pub things: Vec<Thing>,
}

/// The status, its attributes by C's names rather than in C's order of them.
fn named_attrs<S: Serializer>(status: &Status, serializer: S) -> Result<S::Ok, S::Error> {
    let mut value = serde_json::to_value(status).map_err(serde::ser::Error::custom)?;
    // C: attrib.h A_STR, A_INT, A_WIS, A_DEX, A_CON, A_CHA
    let [st, int, wi, dx, co, ch] = &status.attrs;
    value["attrs"] = json!({ "St": st, "Dx": dx, "Co": co, "In": int, "Wi": wi, "Ch": ch });
    value.serialize(serializer)
}

/// A question that an answer given with the call went to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Used {
    pub question: String,
    /// `null` was Escape.
    pub answer: Option<String>,
}

/// What a command that moves came to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Moved {
    /// The squares the hero went over; 0: she did not move.
    pub squares: usize,
    /// The square `x,y` asked for, when the journey ended elsewhere.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_of: Option<String>,
    /// Why it cannot have come there, when the map tells.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<&'static str>,
}

/// A line that the game placed on a square.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Placed {
    pub message: String,
    pub x: usize,
    pub y: usize,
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
    /// The questions the call's answers went to, in order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub used: Vec<Used>,
    /// The answers of the call that no question took.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unused: Vec<Option<String>>,
    /// The turns that passed in the call, when any did.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turns: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moved: Option<Moved>,
    /// The squares of the messages that have one.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub at: Vec<Placed>,
    pub state: State,
    /// Only once the game is over.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<End>,
    /// Only in the reply of `branch_game`: the game it was made from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<BranchOf>,
    /// The level of the state, which the client's things are of.
    #[serde(skip)]
    pub level: String,
}
