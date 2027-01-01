//! Nava from the player's seat, and the MCP server over it.
//!
//! [`Seat`] is one game: the commands, the questions and the knowledge a player has. It
//! drives [`nava_agent::AgentSession::command`], as the page and the terminal do, and
//! holds no rule and no text of the game. [`Games`] keeps the seats of a directory, and
//! [`protocol`] and [`http`] give them to a client.

mod ask;
mod flow;
mod headers;
mod held;
pub mod http;
mod http_gate;
mod play;
mod player;
mod present;
pub mod protocol;
mod reading;
mod replay;
mod resources;
mod rpc;
mod run;
mod seat;
mod server;
mod stdio;
mod tape;
mod thread;
mod turn;
mod watch;

pub use held::Held;
pub use replay::{replay, Replayed};
pub use run::{run_http, run_stdio};
pub use seat::Seat;
pub use server::{games_dir, newest_recording, recordings, Config, Games, Packs};
pub use tape::BranchOf;
pub use turn::{
    Ask, AskKind, Choice, End, Moved, Outcome, Placed, Square, State, Turn, Used, Window,
};
pub use watch::{Call, Watched};
