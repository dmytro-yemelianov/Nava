//! The engine's side of the replay of C oracle traces (`tests/oracle`): the trace's
//! parser and the replay tape. With a tape attached, each C-named draw of the world
//! takes the next recorded C draw instead of the RNG. The loader and the replays are
//! the crate `nethacked-replay`.

mod gen;
mod tape;
mod trace;
mod words;

pub use gen::{Drawn, RawGen};
pub use tape::{Draw, TapeMiss};
pub(crate) use tape::{Replay, Tape};
pub use trace::*;

#[cfg(test)]
mod tests;
