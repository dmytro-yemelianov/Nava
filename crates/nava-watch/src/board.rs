//! The dashboard: where each thing stands and how it is drawn.

use nava_agent::{CellKind, Screen};
use nava_view::{Canvas, View};

use crate::frame::Frame;
use crate::paint::{wrapped, Area, Paint, LETTER, LINE};
use crate::playback::Playback;
use crate::words::Words;

const GROUND: u32 = 0x0012_1216;
const PANEL: u32 = 0x001b_1b21;
const EDGE: u32 = 0x0034_343e;
const TEXT: u32 = 0x00d8_d8dc;
const FAINT: u32 = 0x0080_808c;
const WHY: u32 = 0x00ff_d27a;
const LIVE: u32 = 0x00e0_5050;
const DONE: u32 = 0x005a_7fb0;
const FAULT: u32 = 0x00ff_8070;

/// The colours of C, `CLR_BLACK` first.
const COLORS: [u32; 16] = [
    0x0060_6070,
    0x00c0_4040,
    0x0040_a040,
    0x00b0_8030,
    0x0050_70e0,
    0x00b0_50b0,
    0x0040_a0a0,
    0x00b8_b8b8,
    0x00b8_b8b8,
    0x00ff_9040,
    0x0070_e070,
    0x00f0_e060,
    0x0080_a0ff,
    0x00f0_80f0,
    0x0070_e0e0,
    0x00ff_ffff,
];

const MARGIN: i32 = 8;
const MAP_COLUMNS: i32 = 80;
const MAP_ROWS: i32 = 21;
/// A square of the map is higher than wide, as on a terminal.
const MAP_LINE: i32 = 12;
const SAID_LINES: i32 = 6;
const BAR: i32 = 30;
const LEAST_VIEW: i32 = 96;

/// Where the parts stand.
#[derive(Debug, Clone, Copy)]
pub struct Layout {
    view: Area,
    map: Area,
    below: Area,
    side: Area,
    bar: Area,
    /// The line of moments, which can be clicked.
    pub line: Area,
}

impl Layout {
    pub fn of((w, h): (i32, i32)) -> Self {
        let map_w = MAP_COLUMNS * LETTER;
        let map_h = MAP_ROWS * MAP_LINE;
        // the status has two lines, or three in a narrow place
        let below_h = (3 + SAID_LINES) * LINE + MARGIN;
        let rest = h - map_h - below_h - BAR - 2 * MARGIN;
        let view_h = rest.max(LEAST_VIEW);
        let top = view_h + MARGIN;
        let area = |x, y, w, h| Area { x, y, w, h };
        let side_x = map_w + 3 * MARGIN;
        let bar_y = h - BAR;
        Self {
            view: area(0, 0, w, view_h),
            map: area(MARGIN, top, map_w, map_h),
            below: area(MARGIN, top + map_h + MARGIN, map_w, below_h - MARGIN),
            side: area(side_x, top, w - side_x - MARGIN, bar_y - top - MARGIN),
            bar: area(0, bar_y, w, BAR),
            line: area(MARGIN, bar_y + 2, w - 2 * MARGIN, 10),
        }
    }
}

/// What is drawn.
pub struct Shown<'a> {
    pub playback: &'a Playback,
    pub view: &'a View,
    pub map: Option<&'a Screen>,
    pub words: &'a Words,
    pub fault: Option<&'a str>,
}

pub fn draw(paint: &mut Paint, shown: &Shown) {
    let at = Layout::of(paint.size());
    paint.clear(GROUND);
    let Some(frame) = shown.playback.now() else {
        let (text, color) = match shown.fault {
            Some(fault) => (fault, FAULT),
            None => (shown.words.waits, TEXT),
        };
        let wide = (at.bar.w - 4 * MARGIN) / LETTER;
        return lines(
            paint,
            (2 * MARGIN, 4 * LINE),
            &wrapped(text, wide as usize),
            color,
        );
    };
    draw_view(paint, at.view, shown.view);
    if let Some(map) = shown.map {
        draw_map(paint, at.map, map);
    }
    draw_below(paint, at.below, frame, shown.playback);
    draw_side(paint, at.side, frame, shown);
    draw_bar(paint, &at, frame, shown);
}

fn lines(paint: &mut Paint, (x, y): (i32, i32), each: &[String], color: u32) {
    for (n, line) in each.iter().enumerate() {
        paint.text(x, y + n as i32 * LINE, line, color, 1);
    }
}

fn draw_view(paint: &mut Paint, at: Area, view: &View) {
    let (width, height) = (at.w as usize, at.h as usize);
    let mut pixels = vec![0; width * height];
    view.render_around(&mut Canvas {
        width,
        height,
        pixels: &mut pixels,
    });
    paint.picture(at, &pixels, view.palette());
}

/// A colour half as bright: what is only remembered.
fn dim(color: u32) -> u32 {
    color >> 1 & 0x007f_7f7f
}

/// A sign of the map. The lines of walls go on from one square to the next.
fn draw_cell(paint: &mut Paint, at: Area, ch: char, ink: u32) {
    let line = match ch {
        '|' => Area {
            x: at.x + 3,
            w: 2,
            ..at
        },
        '-' => Area {
            y: at.y + 5,
            h: 2,
            ..at
        },
        _ => return paint.letter(at.x, at.y + 2, ch, ink, 1),
    };
    paint.rect(line, ink);
}

fn draw_map(paint: &mut Paint, at: Area, map: &Screen) {
    paint.rect(at, 0);
    for (row, cells) in map.rows.iter().enumerate() {
        // C's column 0 is never used
        for (column, cell) in cells.iter().skip(1).enumerate() {
            let x = at.x + column as i32 * LETTER;
            let y = at.y + row as i32 * MAP_LINE;
            let square = Area {
                x,
                y,
                w: LETTER,
                h: MAP_LINE,
            };
            let color = COLORS[usize::from(cell.color & 15)];
            let ink = match cell.kind {
                CellKind::Blank => continue,
                CellKind::Hero => {
                    paint.rect(square, WHY);
                    0
                }
                CellKind::Remembered => dim(color),
                _ if cell.pet => {
                    paint.rect(square, dim(color));
                    0x00ff_ffff
                }
                _ => color,
            };
            draw_cell(paint, square, cell.ch, ink);
        }
    }
}

/// The status, and the messages with the newest at the bottom.
fn draw_below(paint: &mut Paint, at: Area, frame: &Frame, playback: &Playback) {
    lines(paint, (at.x, at.y), &frame.status, TEXT);
    let used = frame.status.len() as i32 * LINE + LINE / 2;
    let room = ((at.h - used) / LINE).max(0) as usize;
    let wide = (at.w / LETTER) as usize;
    let mut told: Vec<(String, u32)> = Vec::new();
    for n in (0..=playback.at()).rev() {
        let (each, color) = match n == playback.at() {
            true => (frame, TEXT),
            false => (&playback.frames[n], FAINT),
        };
        let said = each.said.iter().chain(&each.ask);
        let new: Vec<_> = said.flat_map(|s| wrapped(s, wide)).collect();
        told.extend(new.into_iter().rev().map(|line| (line, color)));
        if told.len() >= room {
            break;
        }
    }
    for (n, (line, color)) in told.iter().take(room).rev().enumerate() {
        paint.text(at.x, at.y + used + n as i32 * LINE, line, *color, 1);
    }
}

/// What the player does and why, and the reasons given before.
fn draw_side(paint: &mut Paint, at: Area, frame: &Frame, shown: &Shown) {
    paint.rect(at, PANEL);
    let (x, wide) = (
        at.x + MARGIN,
        ((at.w - 2 * MARGIN) / LETTER).max(1) as usize,
    );
    let end = at.y + at.h - LINE;
    let mut y = at.y + MARGIN;
    paint.text(x, y, shown.words.does, FAINT, 1);
    y += LINE + 2;
    let deed = frame.deed.as_deref().unwrap_or(shown.words.start);
    for line in wrapped(deed, wide / 2).iter().take(3) {
        paint.text(x, y, line, 0x00ff_ffff, 2);
        y += 2 * LINE - 4;
    }
    for line in wrapped(&frame.help, wide).iter().take(2) {
        paint.text(x, y, line, FAINT, 1);
        y += LINE;
    }
    y += LINE / 2;
    let (why, color) = match &frame.why {
        Some(why) => (why.as_str(), WHY),
        None => (shown.words.silent, FAINT),
    };
    for line in wrapped(why, wide) {
        if y > end {
            return;
        }
        paint.text(x, y, &line, color, 1);
        y += LINE;
    }
    y += LINE / 2;
    paint.rect(
        Area {
            x,
            y,
            w: at.w - 2 * MARGIN,
            h: 1,
        },
        EDGE,
    );
    y += LINE / 2;
    draw_reasons(paint, (x, y, end), wide, shown);
}

/// The reasons before this moment, the newest first, as far down as `end`.
fn draw_reasons(paint: &mut Paint, (x, mut y, end): (i32, i32, i32), wide: usize, shown: &Shown) {
    if y > end {
        return;
    }
    paint.text(x, y, shown.words.reasons, FAINT, 1);
    y += LINE + 2;
    let before = shown.playback.frames[..shown.playback.at()].iter().rev();
    for frame in before.filter(|f| f.why.is_some()) {
        let deed = frame.deed.as_deref().unwrap_or_default();
        let head = format!("{} {}  {deed}", shown.words.turn, frame.turn);
        let why = frame.why.as_deref().unwrap_or_default();
        let told = wrapped(&head, wide).into_iter().take(1).map(|l| (l, DONE));
        for (line, color) in told.chain(wrapped(why, wide).into_iter().map(|l| (l, TEXT))) {
            if y > end {
                return;
            }
            paint.text(x, y, &line, color, 1);
            y += LINE;
        }
        y += LINE / 3;
    }
}

fn draw_bar(paint: &mut Paint, at: &Layout, frame: &Frame, shown: &Shown) {
    draw_line(paint, at.line, shown.playback);
    draw_state(paint, at.bar, frame, shown);
}

/// The line of moments, a mark at each with a `why`, and the place of the one shown.
fn draw_line(paint: &mut Paint, line: Area, play: &Playback) {
    let middle = Area {
        y: line.y + 4,
        h: 2,
        ..line
    };
    paint.rect(middle, EDGE);
    let place =
        |n: usize| line.x + (n as i64 * i64::from(line.w - 1) / play.last().max(1) as i64) as i32;
    let here = place(play.at());
    paint.rect(
        Area {
            w: here - line.x,
            ..middle
        },
        DONE,
    );
    for (n, _) in play
        .frames
        .iter()
        .enumerate()
        .filter(|(_, f)| f.why.is_some())
    {
        paint.rect(
            Area {
                x: place(n),
                y: line.y + 1,
                w: 1,
                h: 3,
            },
            WHY,
        );
    }
    paint.rect(
        Area {
            x: here - 1,
            w: 3,
            ..line
        },
        0x00ff_ffff,
    );
}

/// The words under the line: live or not, the turn, the speed and the keys.
fn draw_state(paint: &mut Paint, bar: Area, frame: &Frame, shown: &Shown) {
    let (words, play) = (shown.words, shown.playback);
    let (state, color) = match (shown.fault, frame.over && play.at() == play.last()) {
        (Some(fault), _) => (fault, FAULT),
        (None, true) => (words.over, WHY),
        _ if play.is_live() => (words.live, LIVE),
        _ if play.playing() => (words.plays, DONE),
        _ => (words.paused, WHY),
    };
    let y = bar.y + 16;
    paint.text(MARGIN, y, state, color, 1);
    let (whole, part) = (play.speed() / 100, play.speed() % 100);
    let speed = match part {
        0 => format!("x{whole}"),
        _ => format!("x{whole}.{}", part.to_string().trim_end_matches('0')),
    };
    let told = format!(
        "{} {}   {}/{}   {speed}",
        words.turn,
        frame.turn,
        play.at(),
        play.last()
    );
    let x = MARGIN + (state.chars().count() as i32 + 3) * LETTER;
    paint.text(x, y, &told, TEXT, 1);
    let keys = words.keys.chars().count() as i32 * LETTER;
    let right = bar.w - MARGIN - keys;
    if right > x + (told.chars().count() as i32 + 2) * LETTER {
        paint.text(right, y, words.keys, FAINT, 1);
    }
}

/// The moment of the line of moments at `x`.
pub fn moment_at(line: Area, x: i32, last: usize) -> usize {
    let along = (x - line.x).clamp(0, line.w - 1) as usize;
    (along * last + (line.w as usize - 1) / 2) / (line.w as usize - 1).max(1)
}
