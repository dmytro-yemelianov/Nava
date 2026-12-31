//! A screen of the handbook or of the pack editor as lines of dressed text, and how it is put on
//! the terminal.

use crossterm::{
    cursor::MoveTo,
    queue,
    style::{Attribute, Color, Print, ResetColor, SetAttribute, SetForegroundColor},
    terminal::{Clear, ClearType},
};
use std::io::{self, Write};

/// The widest a screen is drawn: longer lines are hard to read.
const WIDEST: usize = 100;

/// The columns and rows of a screen on a terminal of `cols` x `rows`.
pub(crate) fn room((cols, rows): (u16, u16)) -> (usize, usize) {
    let cols = usize::from(cols).min(WIDEST);
    (cols.max(20), usize::from(rows).max(6))
}

/// What a piece of text is, which says how it looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Look {
    Plain,
    Title,
    Heading,
    /// A note, a label or a hint.
    Dim,
    Link,
    /// The link or the row that Enter takes.
    Chosen,
    Wrong,
    Glyph(Color),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Piece {
    pub text: String,
    pub look: Look,
}

pub(crate) fn piece(text: impl Into<String>, look: Look) -> Piece {
    let text = text.into();
    Piece { text, look }
}

pub(crate) type Line = Vec<Piece>;

/// `text` cut to `cols`, with `…` for what is left out.
pub(crate) fn cut(text: &str, cols: usize) -> String {
    match text.chars().count() > cols {
        true => {
            let kept: String = text.chars().take(cols.saturating_sub(1)).collect();
            kept + "…"
        }
        false => text.to_string(),
    }
}

/// `text` in lines of at most `cols`, broken at spaces.
pub(crate) fn wrapped(text: &str, cols: usize) -> Vec<String> {
    let cells: Vec<(char, ())> = text.chars().map(|c| (c, ())).collect();
    let line = |cells: &[(char, ())]| cells.iter().map(|(c, ())| c).collect();
    broken(&cells, cols).into_iter().map(line).collect()
}

/// `cells` in lines of at most `cols`: broken at a space, which is left out, or inside a
/// word longer than a line.
pub(crate) fn broken<T>(cells: &[(char, T)], cols: usize) -> Vec<&[(char, T)]> {
    let mut lines = Vec::new();
    let mut rest = cells;
    while rest.len() > cols {
        // the space may stand right after a full line
        let space = rest[..=cols].iter().rposition(|(c, _)| *c == ' ');
        let (end, next) = match space {
            Some(at) if at > 0 => (at, at + 1),
            _ => (cols, cols),
        };
        lines.push(&rest[..end]);
        rest = &rest[next..];
    }
    lines.push(rest);
    lines
}

/// The lines of a screen, from the top, and the cursor of a line being typed.
#[derive(Debug, Default)]
pub(crate) struct Frame {
    pub lines: Vec<Line>,
    pub cursor: Option<(usize, usize)>,
}

fn dress(out: &mut impl Write, look: Look) -> io::Result<()> {
    let color = match look {
        Look::Plain => Color::White,
        Look::Title => Color::Yellow,
        Look::Heading => Color::Cyan,
        Look::Dim => Color::Grey,
        Look::Link | Look::Chosen => Color::Green,
        Look::Wrong => Color::Red,
        Look::Glyph(color) => color,
    };
    if look == Look::Chosen {
        queue!(out, SetAttribute(Attribute::Reverse))?;
    }
    queue!(out, SetForegroundColor(color))
}

impl Frame {
    /// `body` under `head`, with `keys` on the last of the `rows`.
    pub fn new(
        head: Vec<Line>,
        body: Vec<Line>,
        keys: String,
        (cols, rows): (usize, usize),
    ) -> Frame {
        let mut lines = head;
        lines.extend(body);
        lines.resize(rows - 1, Line::new());
        lines.push(vec![piece(cut(&keys, cols), Look::Dim)]);
        Frame {
            lines,
            cursor: None,
        }
    }

    /// Draws the lines in the middle of a terminal `cols` wide.
    pub fn draw(&self, out: &mut impl Write, cols: u16) -> io::Result<()> {
        let left = usize::from(cols).saturating_sub(WIDEST) as u16 / 2;
        queue!(out, Clear(ClearType::All))?;
        for (y, line) in self.lines.iter().enumerate() {
            queue!(out, MoveTo(left, y as u16))?;
            for piece in line {
                dress(out, piece.look)?;
                queue!(
                    out,
                    Print(&piece.text),
                    SetAttribute(Attribute::Reset),
                    ResetColor
                )?;
            }
        }
        if let Some((x, y)) = self.cursor {
            // the terminal's own cursor is hidden
            queue!(
                out,
                MoveTo(left + x as u16, y as u16),
                SetAttribute(Attribute::Reverse),
                Print(' '),
                SetAttribute(Attribute::Reset)
            )?;
        }
        Ok(())
    }

    #[cfg(test)]
    pub fn text(&self) -> Vec<String> {
        let line = |l: &Line| l.iter().map(|p| p.text.as_str()).collect();
        self.lines.iter().map(line).collect()
    }
}

pub(crate) fn clear(out: &mut impl Write) -> io::Result<()> {
    queue!(out, Clear(ClearType::All))?;
    out.flush()
}

/// The first row shown so that row `at` of `len` is among the `rows` seen from `top`.
pub(crate) fn scrolled(top: usize, at: usize, rows: usize, len: usize) -> usize {
    let least = (at + 1).saturating_sub(rows);
    top.clamp(least, at.max(least))
        .min(len.saturating_sub(rows))
}
