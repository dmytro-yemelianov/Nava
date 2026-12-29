//! What a key is under the option `number_pad` (C `cmd.c reset_commands` and the commands'
//! own table): the key that does the same under the default key map.

/// C `sdir`, the walk letters, and `ndir`, their digits.
const SDIR: &str = "hykulnjb";
const NDIR: &str = "47896321";

/// C `M(c)`.
const fn meta(c: u8) -> char {
    (c | 0x80) as char
}

/// The key that under `number_pad` 0 does what `key` does under `pad` (-1 to 4);
/// `None`: the key is bound to nothing. The count prefix `n` is the caller's.
// C: cmd.c reset_commands, commands_init (number_pad)
pub fn pad_key(pad: i8, key: char) -> Option<char> {
    match pad {
        0 => Some(key),
        -1 => Some(swapped(key)),
        _ => numbered(pad, key),
    }
}

/// `number_pad:-1`, the German keyboard: `y` and `z` change places.
fn swapped(key: char) -> char {
    const PAIRS: [(char, char); 6] = [
        ('y', 'z'),
        ('Y', 'Z'),
        ('\x19', '\x1a'),
        (meta(b'y'), meta(b'z')),
        (meta(b'Y'), meta(b'Z')),
        (meta(0x19), meta(0x1a)),
    ];
    let other = |&(y, z): &(char, char)| match key {
        k if k == y => Some(z),
        k if k == z => Some(y),
        _ => None,
    };
    PAIRS.iter().find_map(other).unwrap_or(key)
}

fn numbered(pad: i8, key: char) -> Option<char> {
    // C: cmd.c reset_commands, pcHack_compat (2 and 4) and phone_layout (3 and 4)
    let (pc_hack, phone) = (pad == 2 || pad == 4, pad >= 3);
    let byte = u8::try_from(key).ok();
    let digit = byte
        .map(|b| (b & 0x7f) as char)
        .filter(char::is_ascii_digit);
    if let (Some(digit), Some(byte)) = (digit, byte) {
        let digit = match digit {
            '1' | '2' | '3' if phone => char::from(digit as u8 + 6),
            '7' | '8' | '9' if phone => char::from(digit as u8 - 6),
            _ => digit,
        };
        return digit_key(pc_hack, digit, byte >= 0x80, key);
    }
    aliased(key)
}

/// A digit, `with_meta` as Alt makes it: a walk, a run, or a prefix.
fn digit_key(pc_hack: bool, digit: char, with_meta: bool, key: char) -> Option<char> {
    let way = NDIR.find(digit).and_then(|i| SDIR.chars().nth(i));
    match (digit, with_meta) {
        ('5', false) => Some('G'),
        ('5', true) => Some('g'),
        ('0', false) => None, // C binds nothing to it (cmd.c ddoinv has only `i`)
        ('0', true) if pc_hack => Some('I'),
        ('0', true) => Some(key),
        (_, false) => way,
        (_, true) => way.map(|c| c.to_ascii_uppercase()),
    }
}

/// The letters the walk keys leave free, and what C's table has for them.
fn aliased(key: char) -> Option<char> {
    Some(match key {
        'h' => '?',
        'j' => meta(b'j'),
        'k' => '\x04',
        'l' => meta(b'l'),
        'N' => meta(b'n'),
        'u' => meta(b'u'),
        '-' => 'F',
        '\x0c' => '\x12',
        '\x0e' => meta(b'A'),
        'y' | 'b' | 'n' | 'Y' | 'B' | 'H' | 'J' | 'K' | 'L' | 'U' => return None,
        '\x08' | '\n' | '\x19' | '\x0b' | '\x15' | '\x02' => return None,
        _ => key,
    })
}

/// `keys`, a line that names walk letters, with the keys that walk under `pad`;
/// only the letters standing as `quoted` are changed, or every one without it.
// C: getpos.c getpos_help, cmd.c show_direction_keys (visctrl of the bound key)
pub(crate) fn named_keys(pad: i8, line: &str, quoted: bool) -> String {
    let name = |i: usize, run: bool| -> Option<String> {
        let letter = SDIR.chars().nth(i)?;
        match pad {
            0 => None,
            -1 => {
                let z = swapped(letter);
                Some(if run { z.to_ascii_uppercase() } else { z }.into())
            }
            _ => {
                let digit = NDIR.chars().nth(i)?;
                let phone = |d: char| match d {
                    '1' | '2' | '3' if pad >= 3 => char::from(d as u8 + 6),
                    '7' | '8' | '9' if pad >= 3 => char::from(d as u8 - 6),
                    d => d,
                };
                let digit = phone(digit);
                Some(match run {
                    true => format!("M-{digit}"),
                    false => digit.into(),
                })
            }
        }
    };
    let mut out = line.to_string();
    for (i, letter) in SDIR.chars().enumerate() {
        for (from, run) in [(letter, false), (letter.to_ascii_uppercase(), true)] {
            let Some(to) = name(i, run) else { continue };
            out = match quoted {
                true => out.replace(&format!("'{from}'"), &format!("'{to}'")),
                false => out.replace(from, &to),
            };
        }
    }
    out
}

#[cfg(test)]
#[path = "keypad_tests.rs"]
mod tests;
