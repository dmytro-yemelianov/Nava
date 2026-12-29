//! Which stubs can account for a call that differs from C.

use std::collections::BTreeSet;

/// The kind of a call's first difference.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum First {
    /// Rust drew where C had no draw left.
    DrawPastC,
    /// A draw that is not C's next, or C's draws that Rust did not make.
    Draw,
    /// A panic that is not a draw.
    Panic,
    /// Every draw agreed: the return, a message or the state differs.
    Other,
}

/// The stubs that can account for a call's first difference (GR10-8). A stub
/// does less than C's function: it leaves out C's draws, messages and changes
/// of state, or its result sends the caller elsewhere at once. So a draw that
/// went wrong is a stub's only when the stub was entered after the last draw
/// that agreed; a draw Rust makes after C's last one, and a panic, are the
/// call's own; a difference with every draw agreed is any stub's it entered.
pub(super) fn excusing_stubs(
    log: &[(&'static str, usize)],
    first: First,
    taken: usize,
) -> BTreeSet<&'static str> {
    let at = |p: usize| match first {
        First::DrawPastC | First::Panic => false,
        First::Draw => p == taken,
        First::Other => p <= taken,
    };
    log.iter()
        .filter(|(_, p)| at(*p))
        .map(|(s, _)| *s)
        .collect()
}
