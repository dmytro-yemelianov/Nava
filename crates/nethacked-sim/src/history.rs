//! What C keeps of her past for the lists and pages: `u.uachieved` and the
//! chronicle, the Oracle's and the novels' state (`u.uevent`, `svo.oracle_loc`,
//! `context.novel`, `context.tribute`), `u.uroleplay`, `urealtime` and the
//! gender she started as.

use nethacked_data::lore::ORACLES;
use serde::{Deserialize, Serialize};

/// C `struct gamelog_line` (hack.h): a line of the chronicle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChronicleLine {
    pub turn: u64,
    /// C's `LL_` bits ([`nethacked_data::achievements`]).
    pub flags: u32,
    pub text: String,
}

/// C `go.oracle_flg`: whether the oracles file has been read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum OracleFile {
    #[default]
    NotLoaded,
    Loaded,
    Failed,
}

/// C `svo.oracle_loc`, `oracle_cnt` and `go.oracle_flg` (rumors.c). `loc`
/// holds indices into [`ORACLES`], slot 0 the special one; a told one is
/// replaced by the last (`loc.swap_remove`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Oracles {
    pub file: OracleFile,
    pub loc: Vec<u16>,
}

impl Oracles {
    /// C `init_oracles`: every oracle is to be told.
    // C: rumors.c init_oracles
    pub fn load(&mut self) {
        self.loc = (0..ORACLES.len() as u16).collect();
        self.file = OracleFile::Loaded;
    }

    /// C `svo.oracle_cnt`.
    pub fn count(&self) -> usize {
        self.loc.len()
    }
}

/// C `struct novel_tracking` (context.h): the passages left of the novel read
/// last.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NovelTracking {
    /// The `o_id` of the novel.
    pub id: u32,
    pub count: u32,
    pub pasg: [i8; 30],
}

/// C `struct u_roleplay` (you.h): the conducts chosen at the start and the
/// counts of bones and rerolls. All are off and zero in a new game.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Roleplay {
    pub blind: bool,
    pub nudist: bool,
    pub deaf: bool,
    pub pauper: bool,
    pub reroll: bool,
    pub numbones: u32,
    pub numrerolls: u32,
}

/// C `urealtime`: the seconds she has played. The host tells the time
/// ([`crate::SimulationWorld::start_session`]); with no clock nothing is
/// counted and the total stays as it was.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Realtime {
    pub realtime: i64,
    pub start_timing: Option<i64>,
}

impl Realtime {
    /// C `dosave0` and `really_done`: the time since `start_timing` is added.
    // C: save.c dosave0, end.c really_done
    pub fn settled(&self, now: Option<i64>) -> Self {
        let played = self.start_timing.zip(now).map_or(0, |(from, to)| to - from);
        Realtime {
            realtime: self.realtime + played,
            start_timing: now,
        }
    }
}

/// The hero's past, saved with the game.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct History {
    /// C `ubirthday`: the host's time when the game began, for the record; the seed stays
    /// what the shop's and the garments' texts come from.
    pub birthday: Option<i64>,
    /// C `u.uachieved`: the achievements in the order gained; a rank gained
    /// as a woman is negative.
    pub uachieved: Vec<i8>,
    /// C `gg.gamelog`.
    pub chronicle: Vec<ChronicleLine>,
    pub oracles: Oracles,
    /// C `u.uevent.amulet_wish`: the Amulet has given its wish.
    pub amulet_wish: bool,
    /// C `u.uevent.minor_oracle`, `major_oracle` and `read_tribute`.
    pub minor_oracle: bool,
    pub major_oracle: bool,
    pub read_tribute: bool,
    pub novel: NovelTracking,
    /// C `context.tribute.Deathnotice`: Death has seen her novel.
    pub deathnotice: bool,
    /// C `context.tribute.bookstock`: a bookstore of this game has had its novel.
    pub bookstock: bool,
    pub fruits: crate::fruit::Fruits,
    pub roleplay: Roleplay,
    pub urealtime: Realtime,
    /// C `flags.initgend` being female: her gender at the start.
    pub started_female: bool,
    /// C `iflags.tux_penalty`: a Monk in body armor.
    pub tux_penalty: bool,
}

#[cfg(test)]
mod tests {
    use super::{Oracles, Realtime};

    // C: rumors.c init_oracles, save.c dosave0
    #[test]
    fn the_oracles_load_whole_and_the_time_played_adds_up() {
        let mut o = Oracles::default();
        o.load();
        assert_eq!(o.count(), nethacked_data::lore::ORACLES.len());
        assert_eq!(o.loc[0], 0);
        let t = Realtime {
            realtime: 5,
            start_timing: Some(100),
        };
        assert_eq!(t.settled(Some(160)).realtime, 65);
        assert_eq!(t.settled(None).realtime, 5);
    }
}
