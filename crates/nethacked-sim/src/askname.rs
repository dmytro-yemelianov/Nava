//! The hero's name as it is typed (C `tty_askname`): the rule both frontends reach.

/// C `PL_NSIZ` (global.h:401): a name is shorter.
pub const PL_NSIZ: usize = 32;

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
