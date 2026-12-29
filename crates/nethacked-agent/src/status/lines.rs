//! The status lines as text: C's classic two (`botl.c do_statusline1`,
//! `do_statusline2`), and the layout of the terminal's window port
//! (`wintty.c render_status`) where an option of `O` asks for more.

use nethacked_i18n::Messages;
use nethacked_sim::{Attr, SimulationWorld};

use super::{conditions, describe_level, max_rank_len, status_of, Status};

/// The columns of the first line, C's `COLNO` terminal.
const LINE_WIDTH: usize = 80;

/// The columns of the title inside the bar of hit points.
// C: wintty.c render_status, `bar[30 + 1]`
const BAR_WIDTH: usize = 30;

/// The lines of status as the screen shows them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusLines {
    /// Two lines, or three under `statuslines:3`.
    pub lines: Vec<String>,
    /// `hitpointbar`: the first line begins with `[`, the title and `]`.
    pub bar: Option<BarSpan>,
}

/// The bar of hit points: it starts in column 1 of the first line.
// C: wintty.c render_status (`hitpointbar`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BarSpan {
    /// The columns shown inverse, from column 1.
    pub filled: usize,
    /// All 30 columns of the bar blink.
    pub critical: bool,
}

pub(super) fn screen_lines(
    w: &SimulationWorld,
    width: usize,
    time: bool,
    exp: bool,
) -> StatusLines {
    let s = status_of(w);
    let bar = s.hp_bar.map(|hp| BarSpan {
        filled: filled_columns(hp.percent),
        critical: hp.critical,
    });
    let extras = extras(&s);
    let version = s.version.as_deref().map(|v| format!(" {v}"));
    let three = w.options.screen.statuslines == 3;
    let first = match &bar {
        Some(b) => bar_line(&s, w, b.critical, !three),
        None => line1(w, &s, !three),
    };
    let mut lines = vec![first];
    if three {
        lines.extend(three_line_rows(w, &s, time, exp, width, &extras));
    } else {
        let tail_len = len(&extras) + version.as_deref().map_or(0, len);
        let room = width.saturating_sub(tail_len);
        lines.push(line2(w, &s, room, time, exp) + &extras);
    }
    if let (Some(version), Some(last)) = (&version, lines.last_mut()) {
        right_justify(last, version, width);
    }
    StatusLines {
        lines: lines.iter().map(|line| cut(line, width)).collect(),
        bar,
    }
}

/// C's classic two lines, as the dump log writes them.
// C: end.c dump_everything (do_statusline1, do_statusline2)
pub(crate) fn classic_lines(
    w: &SimulationWorld,
    width: usize,
    time: bool,
    exp: bool,
) -> [String; 2] {
    let s = status_of(w);
    let version = s
        .version
        .as_deref()
        .map_or_else(String::new, |v| format!(" {v}"));
    let second = line2(w, &s, width.saturating_sub(len(&version)), time, exp) + &version;
    [line1(w, &s, true), second].map(|line| cut(&line, width))
}

/// `weaponstatus`, `armorstatus` and `terrainstatus`, each after a space.
// C: botl.c INIT_BLSTAT (weapon, armor, terrain: " %s")
fn extras(s: &Status) -> String {
    [&s.weapon, &s.armor, &s.terrain]
        .into_iter()
        .flatten()
        .filter(|text| !text.is_empty())
        .map(|text| format!(" {text}"))
        .collect()
}

fn len(text: &str) -> usize {
    text.chars().count()
}

/// At 100 percent the whole bar; else at least one column, at most 29.
// C: wintty.c render_status, `bar_pos`
fn filled_columns(percent: u8) -> usize {
    match usize::from(percent) {
        0 => 0,
        p if p >= 100 => BAR_WIDTH,
        p => (BAR_WIDTH * p / 100).clamp(1, BAR_WIDTH - 1),
    }
}

/// The version ends one column short of the edge, where there is room.
// C: wintty.c render_status (BL_VERS last in its row)
fn right_justify(line: &mut String, version: &str, width: usize) {
    let start = width.saturating_sub(len(version) + 1);
    let pad = start.saturating_sub(len(line));
    line.extend(std::iter::repeat_n(' ', pad));
    line.push_str(version);
}

/// "St:17 Dx:12 ..." in C's order.
fn attributes(w: &SimulationWorld, s: &Status) -> String {
    let attrs = [
        ("St", Attr::Str),
        ("Dx", Attr::Dex),
        ("Co", Attr::Con),
        ("In", Attr::Int),
        ("Wi", Attr::Wis),
        ("Ch", Attr::Cha),
    ];
    let label = |c| Messages::status_label(c, w.locale);
    let texts = attrs.map(|(c, a)| format!("{}:{}", label(c), s.attrs[a.index()]));
    texts.join(" ")
}

/// C pads the title to `mrank_sz + 15`; the labels of a language longer than
/// C's make the line pass 80 columns (`LINE_WIDTH`), so the pad gives way first (F90), never
/// below the title and its two blanks. `align`: the alignment ends the line.
// C: botl.c do_statusline1
fn line1(w: &SimulationWorld, s: &Status, align: bool) -> String {
    let mut line = format!("{}  ", s.title);
    let mut tail = attributes(w, s);
    if align {
        tail = format!("{tail}  {}", s.align);
    }
    let room = LINE_WIDTH.saturating_sub(len(&tail));
    let pad = (max_rank_len(w, w.locale) + 15).min(room);
    while len(&line) < pad {
        line.push(' ');
    }
    line + &tail
}

/// The first line with the title as the bar of hit points.
// C: wintty.c render_status (hitpointbar), botl.c repad_with_dashes
fn bar_line(s: &Status, w: &SimulationWorld, critical: bool, align: bool) -> String {
    let mut bar: String = s.title.chars().take(BAR_WIDTH).collect();
    bar.extend(std::iter::repeat_n(' ', BAR_WIDTH - len(&bar)));
    if critical {
        bar = repad_with_dashes(&bar);
    }
    let mut line = format!("[{bar}] {}", attributes(w, s));
    if align {
        line = format!("{line} {}", s.align);
    }
    line
}

/// Pairs of blanks at the end become a blank and a dash.
// C: botl.c repad_with_dashes
fn repad_with_dashes(text: &str) -> String {
    let mut chars: Vec<char> = text.chars().collect();
    let mut end = chars.len();
    while end >= 2 && chars[end - 1] == ' ' && chars[end - 2] == ' ' {
        chars[end - 1] = '-';
        end -= 2;
    }
    chars.into_iter().collect()
}

/// "HP:16(16) Pw:2(2) AC:6 " (`ac`: the width of the armour class).
fn health(w: &SimulationWorld, s: &Status, ac: usize) -> String {
    let label = |c| Messages::status_label(c, w.locale);
    let (hp, pw) = (s.hp.min(9999), s.pw.min(9999));
    let (hpmax, pwmax) = (s.hpmax.min(9999), s.pwmax.min(9999));
    let (hp_l, pw_l, ac_l) = (label("HP"), label("Pw"), label("AC"));
    format!(
        "{hp_l}:{hp}({hpmax}) {pw_l}:{pw}({pwmax}) {ac_l}:{:<ac$}",
        s.ac
    )
}

fn experience(w: &SimulationWorld, s: &Status, exp: bool) -> String {
    let label = |c| Messages::status_label(c, w.locale);
    if let Some(hd) = s.hd {
        format!("{}:{hd}", label("HD"))
    } else if exp {
        format!("{}:{}/{}", label("Xp"), s.xl, s.exp)
    } else {
        format!("{}:{}", label("Xp"), s.xl)
    }
}

fn turns(w: &SimulationWorld, s: &Status, time: bool) -> String {
    let label = |c| Messages::status_label(c, w.locale);
    if time {
        format!("{}:{}", label("T"), s.turn)
    } else {
        String::new()
    }
}

fn place_and_gold(w: &SimulationWorld, s: &Status) -> String {
    format!("{} $:{:<2}", describe_level(w), s.gold.clamp(0, 999_999))
}

// C: botl.c do_statusline2 (the gold symbol is `$`)
fn line2(w: &SimulationWorld, s: &Status, width: usize, time: bool, exp: bool) -> String {
    let dloc = place_and_gold(w, s);
    let hlth = health(w, s, 2);
    let expr = experience(w, s, exp);
    let tmmv = turns(w, s, time);
    let mut cond = condition_text(w, s);
    if w.options.autopickup {
        cond.push_str(" @"); // ours: that the hero picks up by herself
    }
    let (dln, hln, xln, tln, cln) = (len(&dloc), len(&hlth), len(&expr), len(&tmmv), len(&cond));
    if dln + 1 + hln + 1 + xln + 1 + tln + 1 + cln <= width {
        return format!("{dloc} {hlth} {expr} {tmmv} {cond}");
    }
    let line = if dln + 1 + hln + 1 + xln + 1 + cln <= width {
        format!("{dloc} {hlth} {expr} {cond} {tmmv}")
    } else if dln + 1 + hln + 1 + cln <= width {
        format!("{dloc} {hlth} {cond} {expr} {tmmv}")
    } else {
        format!("{hlth} {cond} {dloc} {expr} {tmmv}")
    };
    mungspaces(&line)
}

/// The second and third rows: the alignment, the numbers, hunger and load;
/// then the level, the turns, the conditions and the extra fields.
// C: wintty.c threelineorder, tty_status_update (no blank before the first
// field of a row, none after hunger), render_status (the conditions of the third row
// begin in the column of hunger on the second)
fn three_line_rows(
    w: &SimulationWorld,
    s: &Status,
    time: bool,
    exp: bool,
    width: usize,
    extras: &str,
) -> [String; 2] {
    let gold = s.gold.clamp(0, 999_999);
    let numbers = format!(
        "{} $:{gold} {} {}",
        s.align,
        health(w, s, 0),
        experience(w, s, exp)
    );
    let hunger_at = len(&numbers);
    let mut second = numbers;
    if !s.hunger.is_empty() {
        second.push_str(&format!(" {}", s.hunger.trim_end()));
    }
    if !s.encumbrance.is_empty() {
        second.push_str(&format!(" {}", s.encumbrance));
    }
    let mut third = describe_level(w);
    let tmmv = turns(w, s, time);
    if !tmmv.is_empty() {
        third = format!("{} {tmmv}", third.trim_end());
    }
    let mut cond: String = s.conditions.iter().map(|c| format!(" {c}")).collect();
    if w.options.autopickup {
        cond.push_str(" @"); // ours, as in the two lines
    }
    if !cond.is_empty() {
        let start = condition_column(len(&third), len(&cond), hunger_at, width);
        let pad = start.saturating_sub(len(&third));
        third.extend(std::iter::repeat_n(' ', pad));
        third.push_str(&cond);
    }
    third.push_str(extras);
    [second, third]
}

/// Where the conditions start, from 0: under hunger when they fit there, else
/// against the right edge, else where they are.
// C: wintty.c render_status (`cstart`)
fn condition_column(at: usize, length: usize, hunger_at: usize, width: usize) -> usize {
    if at < hunger_at && hunger_at + 1 + length < width.saturating_sub(1) {
        hunger_at
    } else if at + 1 + length < width.saturating_sub(1) {
        width - length - 1
    } else {
        at
    }
}

/// C's condition text: each word after a space, hunger padded as C's
/// `hu_stat[]` is.
fn condition_text(w: &SimulationWorld, s: &Status) -> String {
    let fatal = conditions(w).0.len();
    let mut text = String::new();
    for c in &s.conditions[..fatal] {
        text.push_str(&format!(" {c}"));
    }
    if !s.hunger.is_empty() {
        text.push_str(&format!(" {:<8}", s.hunger));
    }
    if !s.encumbrance.is_empty() {
        text.push_str(&format!(" {}", s.encumbrance));
    }
    for c in &s.conditions[fatal..] {
        text.push_str(&format!(" {c}"));
    }
    text
}

/// C `hacklib.c mungspaces`: runs of blanks to one, none at either end.
fn mungspaces(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The line without trailing blanks, cut to `width` characters.
fn cut(line: &str, width: usize) -> String {
    let cut: String = line.chars().take(width).collect();
    cut.trim_end().to_string()
}
