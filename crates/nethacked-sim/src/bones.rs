//! The bones the host keeps, C's bones files: the key of a level, the file of one and
//! its reading. The engine opens no file; the events `BonesTaken` and `BonesMade` tell the
//! host what to delete and keep.
//!
//! A file is two lines of JSON: a header (the version of the format, the ruleset, the
//! `bonesid` and a checksum of the body) and the body. A file that is cut, of another
//! version or ruleset, or edited by hand is refused with C's line.

mod getlev;
mod load;
mod make;
mod things;

use std::collections::BTreeMap;

use nethacked_data::RulesetRef;
use nethacked_dungeon::DungeonLevel;
use nethacked_i18n::Messages;
use serde::{Deserialize, Serialize};

use crate::events::GameEvent;
use crate::fruit::Fruits;
use crate::object_timers::ObjectTimer;
use crate::world::{say, SimulationWorld, StoredLevel};
use crate::worm::Worms;
use nethacked_arena::DLevel;

pub(crate) use getlev::IdMap;

/// The version of the file's format. Another is refused: no old bones are converted.
/// 4 since the squares of a level are written as runs.
const FORMAT: u32 = 4;

/// The host's bones by `bonesid`, at most one for a level.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BonesStore(BTreeMap<String, String>);

#[derive(Debug, Serialize, Deserialize)]
struct Header {
    format: u32,
    ruleset: RulesetRef,
    bonesid: String,
    check: u64,
}

/// What a bones file holds of a level: the level itself (squares, monsters, objects,
/// traps, engravings, regions, lights, rooms and cemetery), and what the engine keeps
/// outside it, the long worms, the timers and the named fruit.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BonesBody {
    pub fruits: Fruits,
    pub level: StoredLevel,
    pub worms: Worms,
    pub timers: Vec<ObjectTimer>,
}

/// FNV-1a: it catches a cut or an edit by hand, not a forger.
fn checksum(text: &str) -> u64 {
    let step = |h: u64, b: u8| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    text.bytes().fold(0xcbf2_9ce4_8422_2325, step)
}

/// The body of a file, or the `bonesid` it was made for when that is another.
fn read_file(text: &str, ruleset: &RulesetRef, bonesid: &str) -> Option<Result<BonesBody, String>> {
    let (head, body) = text.split_once('\n')?;
    let head: Header = serde_json::from_str(head).ok()?;
    if head.format != FORMAT || head.ruleset != *ruleset || head.check != checksum(body) {
        return None;
    }
    if head.bonesid != bonesid {
        return Some(Err(head.bonesid));
    }
    let body: BonesBody = serde_json::from_str(body).ok()?;
    SimulationWorld::is_whole(&body).then_some(Ok(body))
}

/// The ways of `level` that lead to a level of its own dungeon `dnum`, `by` levels further
/// down: a bones file tells them from the level it holds.
// C: save.c savetrapchn, save_stairs; restore.c getlev, rest_stairs
pub(crate) fn shift_ways(level: &mut DungeonLevel, dnum: i16, by: i16) {
    let ways = level.traps.values_mut().filter_map(|t| t.dst.as_mut());
    for (to, dlevel) in ways.chain(level.stairs.iter_mut().map(|s| &mut s.tolev)) {
        if *to == dnum {
            *dlevel += by;
        }
    }
}

impl SimulationWorld {
    /// The key of the bones of `lev`: the dungeon's letter; the role's three-letter code
    /// in the Quest, else `0`; `.`; the special level's letter, else the level's number.
    // C: files.c set_bonesfile_name
    pub fn bonesid(&self, lev: DLevel) -> String {
        let dungeon = usize::try_from(lev.dnum).ok();
        let letter = dungeon.and_then(|i| self.dungeon.dungeons.get(i));
        let letter = letter.map_or(0, |d| d.boneid);
        let role = if self.In_quest(lev) {
            self.role_name().chars().take(3).collect()
        } else {
            String::from("0")
        };
        match self.Is_special(lev) {
            Some(s) => format!("{}{role}.{}", char::from(letter), char::from(s.boneid)),
            None => format!("{}{role}.{}", char::from(letter), lev.dlevel),
        }
    }

    /// The host gives the bones it keeps under `bonesid`.
    pub fn give_bones(&mut self, bonesid: impl Into<String>, file: impl Into<String>) {
        self.host.bones.0.insert(bonesid.into(), file.into());
    }

    /// The bones lying under `bonesid`.
    pub fn bones_file(&self, bonesid: &str) -> Option<&str> {
        self.host.bones.0.get(bonesid).map(String::as_str)
    }

    /// Every bones file the game holds, by `bonesid`: what the host gave and was told to
    /// keep, without those it was told to delete.
    pub fn bones_files(&self) -> impl Iterator<Item = (&str, &str)> {
        let files = self.host.bones.0.iter();
        files.map(|(id, file)| (id.as_str(), file.as_str()))
    }

    /// Makes the file of `body` and tells the host to keep it. As in C none is made
    /// where one lies: then false.
    pub fn keep_bones(
        &mut self,
        bonesid: &str,
        body: &BonesBody,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        if self.host.bones.0.contains_key(bonesid) {
            return false;
        }
        let Ok(body) = serde_json::to_string(body) else {
            return false;
        };
        let header = Header {
            format: FORMAT,
            ruleset: self.ruleset_ref.clone(),
            bonesid: bonesid.into(),
            check: checksum(&body),
        };
        let Ok(header) = serde_json::to_string(&header) else {
            return false;
        };
        let file = format!("{header}\n{body}");
        self.give_bones(bonesid, file.clone());
        events.push(GameEvent::BonesMade {
            bonesid: bonesid.into(),
            file,
        });
        true
    }

    /// Deletes the bones of `bonesid`, and tells the host.
    // C: files.c delete_bonesfile
    pub fn take_bones(&mut self, bonesid: &str, events: &mut Vec<GameEvent>) -> bool {
        let lay = self.host.bones.0.remove(bonesid).is_some();
        if lay {
            events.push(GameEvent::BonesTaken {
                bonesid: bonesid.into(),
            });
        }
        lay
    }

    /// The bones of `bonesid`, if the host gave any. A bad file gives C's line about
    /// unusable bones and is deleted: the level is made anew. `Err` has the `bonesid`
    /// a whole file was made for when it is not this one (C's trickery, the reader's to
    /// deal with).
    // C: part of `getbones` (bones.c)
    pub fn open_bones(
        &mut self,
        bonesid: &str,
        events: &mut Vec<GameEvent>,
    ) -> Result<Option<BonesBody>, String> {
        let Some(text) = self.host.bones.0.get(bonesid) else {
            return Ok(None);
        };
        match read_file(text, &self.ruleset_ref, bonesid) {
            Some(found) => found.map(Some),
            None => {
                if !self.wizard() {
                    say(events, Messages::unusable_bones(self.locale));
                }
                self.take_bones(bonesid, events);
                Ok(None)
            }
        }
    }
}
