//! The hero's name as it is typed (C `tty_askname`): the rule both frontends reach.

use crate::naming::mungspaces;

/// C `PL_NSIZ` (global.h:401): a name is shorter.
pub const PL_NSIZ: usize = 32;

/// A name as a client or an argument gives it: one line of at most [`PL_NSIZ`] - 1
/// characters, runs of blanks as one and none at either end. The lines of `xlogfile` and the
/// names of the files rely on it.
// decided: C keeps the other control characters of a name: they become blanks here, as
// what reads our files may end a line at them
// C: hacklib.c mungspaces; options.c nmcpy; global.h PL_NSIZ
pub fn plname_line(line: &str) -> String {
    let blank = |c: char| match c {
        '\n' => c,
        _ if c.is_control() || c.is_whitespace() => ' ',
        _ => c,
    };
    let name = mungspaces(&line.chars().map(blank).collect::<String>());
    let name: String = name.chars().take(PL_NSIZ - 1).collect();
    name.trim_end().to_string()
}

/// What `askname` keeps of the typed `line`: a letter, `-` and `@` stay, a digit stays but
/// at the start, anything else becomes `_`; what does not fit is left out.
// decided: C takes the letters of ASCII alone, for the sake of its file names: the letters of
// any alphabet are kept, as no name of ours is made of them unchecked. C counts bytes; the
// engine counts characters.
// decided: C gives up after 10 empty answers (`bail`): a page has nowhere to leave to
// C: wintty.c tty_askname
pub fn askname_line(line: &str) -> String {
    let kept = |(at, c): (usize, char)| match c {
        '-' | '@' => c,
        _ if c.is_alphabetic() || (at > 0 && c.is_ascii_digit()) => c,
        _ => '_',
    };
    line.chars()
        .take(PL_NSIZ - 1)
        .enumerate()
        .map(kept)
        .collect()
}

/// Whether the answer names a hero: C asks again while `plnamesuffix` has nothing left
/// before the first `-`.
// C: role.c plnamesuffix
pub fn askname_takes(line: &str) -> bool {
    !line.split('-').next().unwrap_or_default().is_empty()
}
