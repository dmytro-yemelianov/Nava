//! C topten.c: the record file's lines, the list the host gives the game, and what the end of
//! a game does with it. The list is not saved (the host keeps the file).

use nethacked_data::choice_ok::{stats_of, str2role};
use serde::{Deserialize, Serialize};

use crate::world::SimulationWorld;

mod finish;
mod list;
mod names;
mod prscore;
mod rank;
#[cfg(all(test, feature = "oracle"))]
mod tests;
mod xlog;

pub use prscore::prscore;
pub use rank::insert_entry;

/// C `NAMSZ`, `ROLESZ`, `DTHSZ` (global.h).
pub const NAMSZ: usize = 10;
pub const ROLESZ: usize = 3;
pub const DTHSZ: usize = 100;
/// C `config.h` defaults of `sysopt`'s `pointsmin`, `persmax` and `entrymax`.
pub const POINTSMIN: i64 = 1;
pub const PERSMAX: usize = 3;
pub const ENTRYMAX: usize = 100;
/// C `VERSION_MAJOR`, `VERSION_MINOR`, `PATCHLEVEL` (patchlevel.h).
const VERSION: [i32; 3] = nethacked_types::NETHACK_VERSION;

/// One line of the record (C `struct toptenentry`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TopTenEntry {
    /// C `ver_major`, `ver_minor`, `patchlevel`.
    pub version: [i32; 3],
    pub points: i64,
    pub deathdnum: i32,
    pub deathlev: i32,
    pub maxlvl: i32,
    pub hp: i32,
    pub maxhp: i32,
    pub deaths: i32,
    /// yyyymmdd.
    pub deathdate: i64,
    pub birthdate: i64,
    pub uid: i32,
    pub plrole: String,
    pub plrace: String,
    pub plgend: String,
    pub plalign: String,
    pub name: String,
    pub death: String,
}

pub fn clip(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// C `roles[]`, `races[]`' `filecode`: the three first letters of the name.
fn filecode(name: &str) -> String {
    let mut letters = name.chars();
    let first = letters.next().map(|h| h.to_ascii_uppercase());
    first.into_iter().chain(letters.take(ROLESZ - 1)).collect()
}

/// C `genders[]`' `filecode`.
fn gender_code(female: bool) -> &'static str {
    match female {
        true => "Fem",
        false => "Mal",
    }
}

/// C `aligns[1 - type]`' `filecode`.
fn align_code(align: i32) -> &'static str {
    match align.signum() {
        1 => "Law",
        0 => "Neu",
        _ => "Cha",
    }
}

/// Whether the lines of `version` have the letters of the role and the sex alone.
fn before_33(version: [i32; 3]) -> bool {
    version[0] < 3 || (version[0] == 3 && version[1] < 3)
}

/// The codes of the role, race, sex and alignment in the line of a game before 3.3: its two
/// letters tell the role and the sex. The rest of the line is behind them.
// C: topten.c readentry
fn old_codes(rest: &str) -> Option<([String; 4], &str)> {
    let mut letters = rest.chars();
    let (role, sex) = (letters.next()?, letters.next()?);
    let role = role.to_string();
    let named = str2role(&role).is().map(|r| filecode(stats_of(r).name));
    let role = named.unwrap_or(role);
    let unknown = || "?".to_string();
    let codes = [role, unknown(), gender_code(sex != 'M').into(), unknown()];
    Some((codes, letters.as_str().trim_start()))
}

/// A line's entry; none where C reads no points from it.
// C: topten.c readentry
fn read_line(line: &str) -> Option<TopTenEntry> {
    let mut rest = line.trim_start();
    let mut word = || {
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let (w, r) = rest.split_at(end);
        rest = r.trim_start();
        (!w.is_empty()).then_some(w)
    };
    let mut ver = word()?.split('.').map(|p| p.parse::<i32>().ok());
    let version = [ver.next()??, ver.next()??, ver.next()??];
    let mut n = [0i64; 10];
    for slot in &mut n {
        *slot = word()?.parse().ok()?;
    }
    let ([plrole, plrace, plgend, plalign], rest) = if before_33(version) {
        old_codes(rest)?
    } else {
        let mut code = || word().map(|w| clip(w, ROLESZ));
        ([code()?, code()?, code()?, code()?], rest)
    };
    let (name, death) = rest.split_once(',')?;
    let death = death.trim_end_matches('\r');
    if name.is_empty() || death.is_empty() {
        return None;
    }
    let int = |v: i64| i32::try_from(v).ok();
    let y2k = |d: i64| if d < 19_000_000 { d + 19_000_000 } else { d };
    let entry = TopTenEntry {
        version,
        points: n[0],
        deathdnum: int(n[1])?,
        deathlev: int(n[2])?,
        maxlvl: int(n[3])?,
        hp: int(n[4])?,
        maxhp: int(n[5])?,
        deaths: int(n[6])?,
        deathdate: y2k(n[7]),
        birthdate: y2k(n[8]),
        uid: int(n[9])?,
        plrole,
        plrace,
        plgend,
        plalign,
        name: clip(name, NAMSZ),
        death: clip(death, DTHSZ),
    };
    (entry.points >= POINTSMIN).then_some(entry)
}

/// The record's entries in file order. The list ends at a line that does not parse, or has
/// fewer than C's minimum points.
// C: topten.c topten, which reads up to an entry of no points
pub fn parse_record(text: &str) -> Vec<TopTenEntry> {
    let lines = text.lines().filter(|l| !l.trim().is_empty());
    lines.map_while(read_line).collect()
}

/// One record line, newline included.
// C: topten.c writeentry
pub fn record_line(e: &TopTenEntry) -> String {
    let [a, b, c] = e.version;
    let numbers = [
        e.points,
        e.deathdnum.into(),
        e.deathlev.into(),
        e.maxlvl.into(),
        e.hp.into(),
        e.maxhp.into(),
        e.deaths.into(),
        e.deathdate,
        e.birthdate,
        e.uid.into(),
    ];
    let numbers = numbers.map(|n| n.to_string()).join(" ");
    let first = |code: &str| clip(code, 1);
    let codes = match before_33(e.version) {
        true => first(&e.plrole) + &first(&e.plgend),
        false => [&*e.plrole, &e.plrace, &e.plgend, &e.plalign].join(" "),
    };
    let name = match e.name.trim().is_empty() {
        true => "_",
        false => &e.name,
    };
    format!("{a}.{b}.{c} {numbers} {codes} {name},{}\n", e.death)
}

/// The whole record file (C `topten`'s rewrite).
pub fn record_text(list: &[TopTenEntry]) -> String {
    list.iter().map(record_line).collect()
}

impl SimulationWorld {
    /// The record the host keeps (C's `record` file), for this game's end.
    pub fn set_scores(&mut self, record: Vec<TopTenEntry>) {
        self.host.scores = record;
    }

    /// How far the host's zone is ahead of UTC, in seconds; without a call, not at all.
    pub fn set_utc_offset(&mut self, seconds: i64) {
        self.host.utc_offset = seconds;
    }

    /// The host's offset from UTC.
    pub fn utc_offset(&self) -> i64 {
        self.host.utc_offset
    }

    /// The day (yyyymmdd) on which the host says the game ends.
    pub fn set_end_date(&mut self, day: u32) {
        self.host.end_date = Some(i64::from(day));
    }

    /// The record the host gave, with this game's entry after its end.
    pub fn scores(&self) -> &[TopTenEntry] {
        &self.host.scores
    }
}
