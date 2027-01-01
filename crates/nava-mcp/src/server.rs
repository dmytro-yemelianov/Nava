//! The server around the seat: the games of a directory, the rule packs, and the tools a
//! client calls. No protocol: see [`crate::protocol`].

mod branch;
mod calls;
mod games;
mod load;
mod new_game;
mod packs;
mod schema;
mod store;
mod tools;

pub use games::{Config, Games};
pub use packs::Packs;
pub use store::{games_dir, newest_recording, recordings};

use serde_json::{Map, Value};

/// What `tools/list` says.
pub(crate) fn tools(games: &Games) -> Vec<Value> {
    tools::all(games.dev())
}

/// Runs a tool of [`tools()`]: its structured result, or what to do.
pub(crate) fn call(
    games: &mut Games,
    name: &str,
    args: &Map<String, Value>,
) -> Result<Value, String> {
    games.call(name, args)
}
