//! The score list as C shows it (C `topten.c topten`'s display, `outheader`, `outentry`).

use nethacked_i18n::Messages;
use nethacked_types::{Locale, COLNO};

use super::rank::Ranking;
use super::{clip, TopTenEntry, ENTRYMAX, NAMSZ};
use crate::options::EndOptions;

/// C dungeon numbers of the Elemental Planes and Fort Ludios.
const ASTRAL_DNUM: i32 = 7;
const KNOX_DNUM: i32 = 5;

/// What `topten` prints for the ranked entry `t0`, up to the window it is shown in. An answer that
/// `stopped` the disclosure leaves out the place and the list.
// C: topten.c topten
pub(super) fn score_page(
    r: &Ranking,
    t0: &TopTenEntry,
    (options, stopped): (&EndOptions, bool),
    (urexp, loc): (i64, Locale),
) -> Vec<String> {
    let mut out = vec![String::new()];
    if let Some(points) = r.not_beaten {
        out.extend([Messages::topten_not_beaten(points, loc), String::new()]);
    }
    if stopped {
        return out;
    }
    if r.rewrite && r.placed {
        out.extend([
            Messages::topten_place(r.rank0 as i64, ENTRYMAX as i64, loc),
            String::new(),
        ]);
    }
    let (top, around, own) = (options.top as usize, options.around as usize, options.own);
    if top == 0 && around == 0 && !own {
        return out; // skip_scores
    }
    out.push(outheader(loc));
    let mut rank = 1;
    for t1 in &r.list {
        let near = rank + around >= r.rank0 && rank <= r.rank0 + around;
        if rank <= top || near || (own && t1.uid == t0.uid) {
            if rank + around == r.rank0 && r.rank0 > top + around + 1 && !own {
                out.push(String::new());
            }
            out.extend(outentry(rank, t1, urexp, loc));
            if rank == r.rank0 && r.rank1 != 0 {
                out.extend(outentry(0, t0, urexp, loc));
            }
        }
        rank += 1;
    }
    if r.rank0 >= rank {
        out.extend(outentry(0, t0, urexp, loc));
    }
    out
}

// C: topten.c outheader
pub(super) fn outheader(loc: Locale) -> String {
    let (left, right) = Messages::topten_header(loc);
    format!("{left:<width$}{right}", width = COLNO - 9)
}

// C: hacklib.c highc
fn upstart(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|h| h.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

// C: topten.c outentry (the text before the wrap)
fn entry_text(t1: &TopTenEntry, loc: Locale) -> (String, bool) {
    let female = t1.plgend.starts_with('F');
    let fate = |k| Messages::topten_fate(k, female, loc);
    let d = t1.death.as_str();
    if let Some(after) = d.strip_prefix("escaped") {
        let with = after.strip_prefix(" (").unwrap_or("");
        let deepest = Messages::topten_max_level(t1.maxlvl, loc);
        return (format!("{} {with}{deepest}", fate("escaped")), false);
    }
    if d.starts_with("ascended") {
        return (fate("ascended"), false);
    }
    let kinds = [
        ("quit", "quit"),
        ("died of st", "starved"),
        ("choked", "choked"),
        ("poisoned", "poisoned"),
        ("crushed", "crushed"),
        ("petrified by ", "petrified"),
    ];
    let kind = kinds
        .iter()
        .find(|(p, _)| d.starts_with(p))
        .map_or("died", |k| k.1);
    let mut s = fate(kind);
    s.push_str(&entry_place(t1, loc));
    if let Some(rest) = d.strip_prefix("quit ") {
        s.push(' ');
        s.push_str(rest);
    }
    (s, !matches!(kind, "quit" | "starved"))
}

// C: topten.c outentry (where the hero died)
fn entry_place(t1: &TopTenEntry, loc: Locale) -> String {
    if t1.deathdnum == ASTRAL_DNUM {
        let plane = match t1.deathlev {
            -5 => "Astral",
            -4 => "Water",
            -3 => "Fire",
            -2 => "Air",
            -1 => "Earth",
            _ => "Void",
        };
        return Messages::topten_plane(plane, loc);
    }
    let dungeon = Messages::dungeon_name(t1.deathdnum, loc);
    let level = (t1.deathdnum != KNOX_DNUM).then_some(t1.deathlev);
    let max = (t1.deathlev != t1.maxlvl).then_some(t1.maxlvl);
    Messages::topten_where(dungeon, level, max, loc)
}

// C: topten.c outentry
pub(super) fn outentry(rank: usize, t1: &TopTenEntry, urexp: i64, loc: Locale) -> Vec<String> {
    let points = if t1.points != 0 { t1.points } else { urexp };
    let mut line = if rank > 0 {
        format!("{rank:3}")
    } else {
        "   ".into()
    };
    line.push_str(&format!(
        " {points:10}  {}-{}",
        clip(&t1.name, NAMSZ),
        t1.plrole
    ));
    if !t1.plrace.starts_with('?') {
        line.push_str(&format!("-{}", t1.plrace));
    }
    line.push_str(&format!("-{}", t1.plgend));
    if !t1.plalign.starts_with('?') {
        line.push_str(&format!("-{}", t1.plalign));
    }
    line.push(' ');
    let (text, second) = entry_text(t1, loc);
    line.push_str(&text);
    // fixup for closing paren in "escaped... with...Amulet)[max..."
    let paren = line.find(')').filter(|_| t1.death.starts_with("escaped"));
    if let Some(at) = paren {
        match t1.deathdnum == ASTRAL_DNUM {
            true => line.truncate(at),
            false => line.replace_range(at..=at, " "),
        }
    }
    line.push('.');
    if second {
        line.push_str(&format!(
            "  {}.",
            upstart(&t1.death).replacen("; the ", ", the ", 1)
        ));
    }
    let hp = if t1.hp <= 0 {
        "-".to_string()
    } else {
        t1.hp.to_string()
    };
    wrap_entry(line, &hp, t1.maxhp)
}

// C: topten.c outentry (the wrap at the hit point column)
fn wrap_entry(mut line: String, hp: &str, maxhp: i32) -> Vec<String> {
    let mut out = Vec::new();
    let hppos = COLNO - "  Hp [max]".len();
    while line.chars().count() >= hppos {
        let chars: Vec<char> = line.chars().collect();
        let mut bp = (0..chars.len())
            .rev()
            .find(|&i| chars[i] == ' ' && i < hppos)
            .unwrap_or(0);
        if bp <= 15 {
            bp = hppos - 1;
        }
        if bp > 5 && chars[bp - 5..bp].iter().collect::<String>() == " [max" {
            bp -= 5;
        }
        let rest: String = chars[bp..].iter().collect();
        let rest = rest.strip_prefix(' ').unwrap_or(&rest).to_string();
        out.push(chars[..bp].iter().collect());
        line = format!("{:15} {rest}", "");
    }
    let hppos = COLNO - 7 - hp.len();
    let len = line.chars().count();
    if len <= hppos {
        let pad = if maxhp < 10 {
            "  "
        } else if maxhp < 100 {
            " "
        } else {
            ""
        };
        line.push_str(&" ".repeat(hppos - len));
        line.push_str(&format!("{hp} {pad}[{maxhp}]"));
    }
    out.push(line);
    out
}
