//! A row of a menu as tty prints it: the object's symbol where the `-` is
//! (`menu_objsyms`) and the colour of `menucolors` on the words after it.

use crossterm::{
    queue,
    style::{Attribute, Color, Print, ResetColor, SetAttribute, SetForegroundColor},
};
use nethacked_data::NO_COLOR;
use std::io::{self, Write};

use crate::render::color_for;

/// What a row is dressed with.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Dress {
    /// The symbol and its colour.
    pub symbol: Option<(char, u8)>,
    /// The colour and the attribute of the words.
    pub style: Option<(u8, u8)>,
}

/// C's attribute numbers (`ATR_BOLD` 1 to `ATR_INVERSE` 7).
fn attribute(index: u8) -> Option<Attribute> {
    Some(match index {
        1 => Attribute::Bold,
        2 => Attribute::Dim,
        3 => Attribute::Italic,
        4 => Attribute::Underlined,
        5 => Attribute::SlowBlink,
        7 => Attribute::Reverse,
        _ => return None,
    })
}

/// Prints `line`, white, dressed: a row `k - words` has the symbol in the third
/// column and the colour from the fifth; any other line is colored whole.
// C: wintty.c process_menu_window (`attr_n`)
pub(crate) fn print_row(out: &mut impl Write, line: &str, dress: Dress) -> io::Result<()> {
    let chars: Vec<char> = line.chars().collect();
    let part = |from: usize, to: usize| -> String {
        chars[from.min(chars.len())..to.min(chars.len())]
            .iter()
            .collect()
    };
    let lettered =
        chars.len() > 3 && chars[1] == ' ' && "-+#*".contains(chars[2]) && chars[3] == ' ';
    let from = if lettered { 4 } else { 0 };
    queue!(out, SetForegroundColor(Color::White))?;
    match dress.symbol.filter(|_| lettered && "-+".contains(chars[2])) {
        Some((symbol, color)) => queue!(
            out,
            Print(part(0, 2)),
            SetForegroundColor(color_for(color)),
            Print(symbol),
            SetForegroundColor(Color::White),
            Print(part(3, from))
        )?,
        None => queue!(out, Print(part(0, from)))?,
    }
    if let Some((color, attr)) = dress.style {
        if color != NO_COLOR {
            queue!(out, SetForegroundColor(color_for(color)))?;
        }
        if let Some(attr) = attribute(attr) {
            queue!(out, SetAttribute(attr))?;
        }
    }
    queue!(
        out,
        Print(part(from, chars.len())),
        SetAttribute(Attribute::Reset),
        ResetColor
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn printed(line: &str, dress: Dress) -> String {
        let mut out = Vec::new();
        print_row(&mut out, line, dress).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn the_symbol_takes_the_dash_and_the_colour_starts_at_the_words() {
        let dress = Dress {
            symbol: Some((')', 7)),
            style: Some((1, 7)),
        };
        let out = printed("a - a dagger", dress);
        let symbol = out.find(')').unwrap();
        let inverse = out.find("\x1b[7m").unwrap();
        assert!(
            symbol < inverse && inverse < out.find("a dagger").unwrap(),
            "{out:?}"
        );
        assert!(!out.contains(" - "), "{out:?}");
        // a ticked row keeps its mark
        assert!(printed("a * a dagger", dress).contains("a * "));
    }

    #[test]
    fn a_row_of_the_other_language_is_cut_by_letters() {
        let dress = Dress {
            symbol: None,
            style: Some((2, 0)),
        };
        assert!(printed("а - ніж", dress).contains("ніж"));
    }
}
