//! Drawing into the window's pixels. Places are in units: a unit is so many pixels wide as the
//! window is large, and always whole, for the letters are of 8 by 8.

use nava_view::font;

/// The units that the window is to have at least.
const LEAST: (usize, usize) = (960, 540);
/// A letter's side.
pub const LETTER: i32 = 8;
/// From one line of text to the next.
pub const LINE: i32 = 12;

pub struct Paint {
    /// The size in pixels.
    width: usize,
    height: usize,
    unit: usize,
    /// `0x00RRGGBB`, row by row.
    pub pixels: Vec<u32>,
}

/// A place and a size, in units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Area {
    pub fn has(&self, x: i32, y: i32) -> bool {
        (self.x..self.x + self.w).contains(&x) && (self.y..self.y + self.h).contains(&y)
    }
}

/// The letter that the font has for `ch`.
fn plain(ch: char) -> char {
    match ch {
        '·' | '•' => '.',
        '…' => '.',
        '“' | '”' | '„' => '"',
        '‘' => '\'',
        '−' | '‑' => '-',
        '\u{a0}' | '\t' => ' ',
        _ => ch,
    }
}

impl Paint {
    pub fn new(width: usize, height: usize) -> Self {
        let unit = (width / LEAST.0).min(height / LEAST.1).max(1);
        Self {
            width,
            height,
            unit,
            pixels: vec![0; width * height],
        }
    }

    /// Takes the window's size, in pixels.
    pub fn fit(&mut self, width: usize, height: usize) {
        if (self.width, self.height) != (width, height) {
            *self = Self::new(width, height);
        }
    }

    /// The window's size in units.
    pub fn size(&self) -> (i32, i32) {
        (
            (self.width / self.unit) as i32,
            (self.height / self.unit) as i32,
        )
    }

    /// The unit at a pixel.
    pub fn unit_at(&self, x: f64, y: f64) -> (i32, i32) {
        let unit = self.unit as f64;
        ((x / unit) as i32, (y / unit) as i32)
    }

    pub fn clear(&mut self, color: u32) {
        self.pixels.fill(color);
    }

    pub fn rect(&mut self, area: Area, color: u32) {
        let unit = self.unit as i32;
        let clip = |from: i32, len: i32, most: usize| {
            let at = |v: i32| (v * unit).clamp(0, most as i32) as usize;
            at(from)..at(from + len.max(0))
        };
        let columns = clip(area.x, area.w, self.width);
        for y in clip(area.y, area.h, self.height) {
            self.pixels[y * self.width..][columns.clone()].fill(color);
        }
    }

    pub fn letter(&mut self, x: i32, y: i32, ch: char, color: u32, scale: i32) {
        let ch = plain(ch);
        if ch == ' ' {
            return;
        }
        let side = |x, y, w, h| Area { x, y, w, h };
        if !font::has_glyph(ch) {
            return self.rect(
                side(x + 2 * scale, y + 2 * scale, 3 * scale, 3 * scale),
                color,
            );
        }
        for (row, bits) in font::rows(ch).into_iter().enumerate() {
            for column in (0..LETTER).filter(|c| bits >> c & 1 == 1) {
                let at = (x + column * scale, y + row as i32 * scale);
                self.rect(side(at.0, at.1, scale, scale), color);
            }
        }
    }

    pub fn text(&mut self, x: i32, y: i32, text: &str, color: u32, scale: i32) {
        for (n, ch) in text.chars().enumerate() {
            self.letter(x + n as i32 * LETTER * scale, y, ch, color, scale);
        }
    }

    /// Puts an indexed picture of `area`'s size in units there.
    pub fn picture(&mut self, area: Area, indexed: &[u8], palette: &[[u8; 3]; 256]) {
        let (w, unit) = (area.w as usize, self.unit);
        let (left, top) = (area.x as usize * unit, area.y as usize * unit);
        for y in 0..(area.h as usize * unit).min(self.height.saturating_sub(top)) {
            let row = &indexed[y / unit * w..][..w];
            let into = &mut self.pixels[(top + y) * self.width + left..][..w * unit];
            for (to, color) in into.chunks_exact_mut(unit).zip(row) {
                let [r, g, b] = palette[usize::from(*color)];
                to.fill(u32::from_be_bytes([0, r, g, b]));
            }
        }
    }
}

/// `text` in lines of at most `most` letters, broken at spaces where there are any.
pub fn wrapped(text: &str, most: usize) -> Vec<String> {
    let most = most.max(1);
    let mut lines = vec![String::new()];
    for word in text.split_whitespace() {
        let mut word: Vec<char> = word.chars().collect();
        let used = lines.last().map_or(0, |l| l.chars().count());
        if used > 0 && used + 1 + word.len() > most {
            lines.push(String::new());
        } else if used > 0 {
            lines.last_mut().expect("a line").push(' ');
        }
        while word.len() > most {
            let rest = word.split_off(most);
            lines.last_mut().expect("a line").extend(word);
            lines.push(String::new());
            word = rest;
        }
        lines.last_mut().expect("a line").extend(word);
    }
    lines
}
