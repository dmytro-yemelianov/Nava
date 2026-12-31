//! The escapes of a symbol in an option's value.

/// The digits of `base` at the start of `cp`, at most `most`: their value and what follows.
fn digits(cp: &[char], base: u32, most: usize) -> (u32, &[char]) {
    let n = cp
        .iter()
        .take(most)
        .take_while(|c| c.is_digit(base))
        .count();
    let value = cp[..n].iter().filter_map(|c| c.to_digit(base));
    (value.fold(0, |cval, d| cval * base + d), &cp[n..])
}

/// `\n`, `\b`, `\t`, `\r`, `\xnnn` (hex), `\onnn` (octal), `\nnn` (decimal), `^X` (control) and
/// `\mX` (meta).
// C: options.c escapes
pub(super) fn escapes(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    let mut cp = &chars[..];
    let mut out = String::new();
    while !cp.is_empty() {
        // \M has to be followed by something to do meta conversion
        let meta = matches!(cp, ['\\', 'm' | 'M', _, ..]);
        if meta {
            cp = &cp[2..];
        }
        let (cval, rest) = match cp {
            ['^', c, rest @ ..] => (u32::from(*c) & 0x1f, rest),
            ['\\', d, ..] if d.is_ascii_digit() => digits(&cp[1..], 10, 3),
            ['\\', 'o' | 'O', d, ..] if d.is_digit(8) => digits(&cp[2..], 8, 3),
            ['\\', 'x' | 'X', d, ..] if d.is_ascii_hexdigit() => digits(&cp[2..], 16, 2),
            ['\\', c, rest @ ..] => {
                let c = match c {
                    'n' => '\n',
                    't' => '\t',
                    'b' => '\u{8}',
                    'r' => '\r',
                    c => *c,
                };
                (u32::from(c), rest)
            }
            // simple character, or nothing left for \ or ^ to escape
            [c, rest @ ..] => (u32::from(*c), rest),
            [] => break,
        };
        cp = rest;
        let cval = if meta { cval | 0x80 } else { cval };
        out.extend(char::from_u32(cval));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::escapes;

    // C: options.c escapes, its comment
    #[test]
    fn the_escapes_of_a_symbol() {
        assert_eq!(escapes("\\x41\\o101\\65\\n^A"), "AAA\n\u{1}");
        assert_eq!(escapes("\\mA\\x\\"), "\u{c1}x\\");
    }
}
