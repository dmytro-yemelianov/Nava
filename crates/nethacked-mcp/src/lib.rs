//! A game of NetHackED from the player's seat: the commands, the questions and the knowledge
//! a player has, in the shape the server gives a client. No protocol, no files.
//!
//! [`Seat`] drives [`nethacked_agent::AgentSession::command`], as the page and the terminal
//! do. It holds no rule and no text of the game; its own words say only how to answer and
//! why a call was not taken.

mod ask;
mod flow;
mod reading;
mod seat;
mod turn;

pub use seat::Seat;
pub use turn::{Ask, AskKind, Choice, End, Outcome, Square, State, Turn, Window};
