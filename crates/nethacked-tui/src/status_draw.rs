//! Draws the engine's status lines under the map: two, or three under
//! `statuslines:3`, with the bar of hit points over the title.

use crossterm::{
    cursor::MoveTo,
    queue,
    style::{Attribute, Color, Print, ResetColor, SetAttribute, SetForegroundColor},
};
use nethacked_agent::{BarSpan, StatusLines};
use std::io::{self, Write};

/// The row of the first status line under the map.
const STATUS_ROW: u16 = 22;

/// The lines at the foot of a view `height` rows high, `width` columns wide,
/// from `(ox, oy)`. On a terminal too short for the map and them the map is
/// clipped above them (`clip.rs`).
// C: wintty.c tty_create_nhwindow (NHW_STATUS, offy), newclipping
pub(crate) fn draw_status(
    stdout: &mut impl Write,
    (ox, oy): (u16, u16),
    (width, height): (u16, u16),
    status: &StatusLines,
) -> io::Result<()> {
    let count = u16::try_from(status.lines.len()).unwrap_or(2);
    let top = height.saturating_sub(count).min(STATUS_ROW);
    for (i, line) in status.lines.iter().enumerate() {
        let row = top + i as u16;
        if row == 0 || row >= height {
            continue; // the top line is the messages'
        }
        let text: String = line.chars().take(width.into()).collect();
        let text = format!("{text:<w$}", w = usize::from(width));
        queue!(
            stdout,
            MoveTo(ox, oy + row),
            SetForegroundColor(Color::Green)
        )?;
        match status.bar.filter(|_| i == 0) {
            Some(bar) => draw_bar(stdout, &text, bar)?,
            None => queue!(stdout, Print(text))?,
        }
        queue!(stdout, ResetColor)?;
    }
    Ok(())
}

/// `[`, the title with its first `filled` columns inverse, `]` and the rest.
// C: wintty.c render_status (hitpointbar)
fn draw_bar(stdout: &mut impl Write, line: &str, bar: BarSpan) -> io::Result<()> {
    let chars: Vec<char> = line.chars().collect();
    let part = |from: usize, to: usize| -> String {
        let to = to.min(chars.len());
        chars[from.min(to)..to].iter().collect()
    };
    queue!(stdout, Print(part(0, 1)))?;
    if bar.critical {
        queue!(stdout, SetAttribute(Attribute::SlowBlink))?;
    }
    queue!(
        stdout,
        SetAttribute(Attribute::Reverse),
        Print(part(1, 1 + bar.filled)),
        SetAttribute(Attribute::NoReverse),
        Print(part(1 + bar.filled, 31)),
        SetAttribute(Attribute::NoBlink),
        Print(part(31, chars.len()))
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn(height: u16, status: &StatusLines) -> String {
        let mut out = Vec::new();
        draw_status(&mut out, (0, 0), (80, height), status).unwrap();
        String::from_utf8(out).unwrap()
    }

    fn three(bar: Option<BarSpan>) -> StatusLines {
        let lines = ["[Title                         ] x", "second", "third"];
        StatusLines {
            lines: lines.map(String::from).to_vec(),
            bar,
        }
    }

    #[test]
    fn a_third_line_takes_the_25th_row_or_covers_the_map() {
        let row = |n: u16| format!("\x1b[{};1H", n + 1);
        let tall = drawn(25, &three(None));
        assert!(tall.contains(&row(22)) && tall.contains(&row(24)));
        let short = drawn(24, &three(None));
        assert!(short.contains(&row(21)) && !short.contains(&row(24)));
    }

    #[test]
    fn the_bar_is_inverse_over_the_filled_columns_and_blinks_when_critical() {
        let bar = BarSpan {
            filled: 3,
            critical: true,
        };
        let out = drawn(25, &three(Some(bar)));
        assert!(out.contains("\x1b[7mTit\x1b[27mle"), "{out:?}");
        assert!(out.contains("\x1b[5m"), "{out:?}");
    }
}
