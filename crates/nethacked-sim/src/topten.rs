//! C topten.c's record file: its lines, and the list the host gives the game.
//! The list is not saved (the host keeps the file).

use serde::{Deserialize, Serialize};

use crate::world::SimulationWorld;

/// C `NAMSZ`, `ROLESZ`, `DTHSZ` (global.h).
pub const NAMSZ: usize = 10;
pub const ROLESZ: usize = 3;
pub const DTHSZ: usize = 100;
/// C `config.h` default of `sysopt.pointsmin`.
pub const POINTSMIN: i64 = 1;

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

// C: topten.c readentry (3.3 and later lines; older ones count as garbled)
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
    let fields: Vec<String> = (0..4)
        .map(|_| word().map(|w| clip(w, ROLESZ)))
        .collect::<Option<_>>()?;
    if version[0] < 3 || (version[0] == 3 && version[1] < 3) {
        return None;
    }
    let (name, death) = rest.split_once(',')?;
    let death = death.trim_end_matches(['\n', '\r']);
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
        plrole: fields[0].clone(),
        plrace: fields[1].clone(),
        plgend: fields[2].clone(),
        plalign: fields[3].clone(),
        name: clip(name, NAMSZ),
        death: clip(death, DTHSZ),
    };
    (entry.points >= POINTSMIN).then_some(entry)
}

/// The record's entries in file order (C `readentry`). A line that does not
/// parse, or has fewer than C's minimum points, is skipped.
pub fn parse_record(text: &str) -> Vec<TopTenEntry> {
    text.lines().filter_map(read_line).collect()
}

/// One record line, newline included.
// C: part of `writeentry` (topten.c)
pub fn record_line(e: &TopTenEntry) -> String {
    let [a, b, c] = e.version;
    let name = if e.name.trim().is_empty() {
        "_"
    } else {
        e.name.as_str()
    };
    format!(
        "{a}.{b}.{c} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {name},{}\n",
        e.points,
        e.deathdnum,
        e.deathlev,
        e.maxlvl,
        e.hp,
        e.maxhp,
        e.deaths,
        e.deathdate,
        e.birthdate,
        e.uid,
        e.plrole,
        e.plrace,
        e.plgend,
        e.plalign,
        e.death
    )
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

    /// The record the host gave.
    pub fn scores(&self) -> &[TopTenEntry] {
        &self.host.scores
    }
}
impl crate::world::SimulationWorld {
    /// C `classmon`: card E2; `tt_doppel` calls it.
    #[allow(dead_code, clippy::ptr_arg)] // card E2
    pub(crate) fn classmon(&mut self, _plch: &str) -> Option<nethacked_data::MonsterSpeciesId> {
        self.entered_stub("classmon");
        None
    }

    /// C `tt_oname`: card E2; `mk_tt_object` calls it.
    #[allow(dead_code, clippy::ptr_arg)] // card E2
    pub(crate) fn tt_oname(
        &mut self,
        _obj: nethacked_arena::ItemId,
    ) -> Option<nethacked_arena::ItemId> {
        self.entered_stub("tt_oname");
        None
    }

    /// C `writeentry`: card E2; `topten` calls it.
    #[allow(dead_code, clippy::ptr_arg)] // card E2
    pub(crate) fn writeentry(&mut self, _record: &mut String, _entry: &TopTenEntry) {
        self.entered_stub("writeentry");
    }

    /// C `writexlentry`: card E2; `topten` calls it.
    #[allow(dead_code, clippy::ptr_arg)] // card E2
    pub(crate) fn writexlentry(
        &mut self,
        _xlog: &mut String,
        _entry: &TopTenEntry,
        _how: crate::end::EndHow,
    ) {
        self.entered_stub("writexlentry");
    }
}
