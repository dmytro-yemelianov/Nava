//! The end of the game: C end.c `done` (with `savelife`), `done_in_by` and
//! `really_done`'s score, hack.c `losehp`'s death, and mon.c `mondead`'s
//! `mvitals[].died`. The score's running part, C `u.urexp`, is
//! `HeroProgress::urexp`, kept by `more_experienced`.

use std::collections::BTreeMap;

use nethacked_arena::ActorRecord;
use nethacked_data::MonsterSpeciesId;
use nethacked_i18n::Messages;
use nethacked_types::Locale;
use serde::{Deserialize, Serialize};

use crate::progress::HeroProgress;
use crate::world::{KillerFormat, SimulationWorld};
use crate::GameEvent;

mod aftermath;
mod arise;
mod contents;
pub(crate) mod delayed;
mod die;
mod helpless;
mod kept_step;
mod quit;
mod really_done;
mod savelife;
mod valuables;

pub use arise::GraveArise;
pub(crate) use kept_step::{DieAnswer, KeptStep};
pub use quit::Quitting;
pub use valuables::EndValuable;

/// C `pickup.c` killer of a bag of holding's explosion.
pub const MAGICAL_EXPLOSION: &str = "magical explosion";

/// C `enum game_end_types` (hack.h), in C's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum EndHow {
    Died,
    Choking,
    Poisoning,
    Starving,
    Drowning,
    Burning,
    Dissolved,
    Crushing,
    Stoning,
    TurnedSlime,
    Genocided,
    Panicked,
    Tricked,
    Quit,
    Escaped,
    Ascended,
}

/// C `svk.killer`: the name and how "killed by" introduces it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Killer {
    pub format: KillerFormat,
    pub name: String,
}

impl Default for Killer {
    /// C's reset value: `KILLED_BY_AN` and no name.
    fn default() -> Self {
        Self::an("")
    }
}

impl Killer {
    /// `KILLED_BY_AN`: "killed by a jackal".
    pub fn an(name: impl Into<String>) -> Self {
        let name = name.into();
        let format = KillerFormat::KilledByAn;
        Self { format, name }
    }

    /// `KILLED_BY`: "killed by life drainage".
    pub fn by(name: impl Into<String>) -> Self {
        let name = name.into();
        let format = KillerFormat::KilledBy;
        Self { format, name }
    }

    /// `NO_KILLER_PREFIX`: the name alone.
    pub fn bare(name: impl Into<String>) -> Self {
        let name = name.into();
        let format = KillerFormat::NoKillerPrefix;
        Self { format, name }
    }

    /// C `topten.c formatkiller` without the helplessness suffix:
    /// "killed by a jackal". Ukrainian takes no article.
    pub fn text(&self, how: EndHow, locale: Locale) -> String {
        let name = Messages::killer_name(&self.name, locale);
        let (prefix, name) = match self.format {
            KillerFormat::NoKillerPrefix => ("", name),
            KillerFormat::KilledByAn if locale == Locale::En => (
                Messages::killed_by_prefix(how as usize, locale),
                nethacked_i18n::an(&name),
            ),
            _ => (Messages::killed_by_prefix(how as usize, locale), name),
        };
        let field_safe = |c| match c {
            ',' => ';',
            '=' => '_',
            '\t' => ' ',
            c => c,
        };
        let name: String = name.chars().map(field_safe).collect();
        format!("{prefix}{name}")
    }
}

/// One link of C's chain of delayed killers (`struct kinfo`, hack.h:598,
/// the links after `svk.killer`): the cause of a death that comes later
/// (stoning, sliming, sickness), kept by the property that will kill.
/// Saved with the game as C's `save_killers` (end.c:1760) saves the chain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DelayedKiller {
    /// C `kinfo.id`: the `uprops` key (`STONED`, `SLIMED`, `SICK`, ...).
    pub id: i32,
    pub killer: Killer,
}

/// How and when the game ended (C `really_done`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameEnd {
    pub how: EndHow,
    pub killer: Killer,
    /// C `svm.moves` at the end.
    pub turn: u64,
    /// C `depth(&u.uz)`.
    pub depth: i32,
    /// C `deepest_lev_reached(FALSE)`.
    pub deepest: i32,
    /// C `deepest_lev_reached(TRUE)`, the record's `maxlvl`: the Quest is left
    /// out.
    pub maxlvl: i32,
    /// The points: C `u.urexp` after `really_done`'s additions.
    pub score: i64,
    /// C `gd.done_money`: her gold, with what her containers hold.
    pub done_money: i64,
    /// The host's time of the end (C `urealtime.finish_time`), if it gave one.
    #[serde(default)]
    pub endtime: Option<i64>,
    /// The valuables that counted, in the order C lists them; empty unless she escaped
    /// or ascended, and until the second half ran.
    #[serde(default)]
    pub valuables: Vec<EndValuable>,
    /// The artifacts and unique items she carried out, as C lists them; empty when an answer
    /// stopped the disclosure.
    #[serde(default)]
    pub artifacts: Vec<EndArtifact>,
    /// The names of the pets that came along, C `gm.mydogs`.
    #[serde(default)]
    pub pets: Vec<String>,
    /// C `Schroedingers_cat`: the cat in her box is alive.
    #[serde(default)]
    pub cat: bool,
    /// C `taken`: a shopkeeper took her things.
    #[serde(default)]
    pub taken: bool,
    /// Her line in the record; empty for a game of the debug or the explore mode.
    #[serde(default)]
    pub record_line: String,
    /// What C's `topten` prints, up to the score list's last line.
    #[serde(default)]
    pub score_list: Vec<String>,
}

/// One line of C `artifact_score`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndArtifact {
    /// C `the_unique_obj`: it is "The ...".
    pub the: bool,
    pub name: String,
    pub value: i64,
    /// C `currency(value)`.
    pub unit: String,
    pub points: i64,
}

impl GameEnd {
    /// The end of the game at this moment, not yet counted.
    fn now(w: &SimulationWorld, how: EndHow, killer: Killer) -> Self {
        Self {
            how,
            killer,
            turn: w.scheduler.turn,
            depth: w.ending.outside.unwrap_or_else(|| w.cur_depth()),
            deepest: 0,
            maxlvl: 0,
            score: 0,
            done_money: 0,
            endtime: None,
            valuables: Vec::new(),
            artifacts: Vec::new(),
            pets: Vec::new(),
            cat: false,
            taken: false,
            record_line: String::new(),
            score_list: Vec::new(),
        }
    }
}

/// What the first half of `really_done` keeps for the second, saved with the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingEnd {
    /// C `bones_ok`: `can_make_bones` said so.
    pub bones_ok: bool,
}

/// End-of-game bookkeeping. Old saves load as a game in progress with no
/// starting gold, no deaths and nothing vanquished.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndState {
    /// C's `u.uz.dlevel` while she dies out of the dungeon: 0 on the surface, -10 in heaven.
    #[serde(default)]
    pub outside: Option<i32>,
    /// C `u.umoney0`: gold carried at the start; the score counts the gain.
    #[serde(default)]
    pub umoney0: u32,
    /// C `u.umortality`: deaths, survived ones included.
    #[serde(default)]
    pub umortality: u32,
    /// C `svm.mvitals[].died` by species (C's `uchar`, so at most 255).
    #[serde(default)]
    pub died: BTreeMap<MonsterSpeciesId, u8>,
    /// C `svk.killer.next`: the chain of delayed killers, in C's order.
    #[serde(default)]
    pub delayed_killers: Vec<DelayedKiller>,
    /// C's `o_id` of the hero's coins (`splitobj` numbers the thief's part
    /// from it, steal.c:105); `None` while the hero has none, or the coins of
    /// her start, which the engine does not number.
    #[serde(default)]
    pub gold_oid: Option<u32>,
    /// C's `dknown` of the hero's coins, which `oid_price_adjustment` asks;
    /// false while she has none.
    #[serde(default)]
    pub gold_dknown: bool,
    /// Set when the game has ended.
    #[serde(default)]
    pub game: Option<GameEnd>,
    /// C `u.ugrave_arise`.
    #[serde(default)]
    pub ugrave_arise: GraveArise,
    /// The second half still to run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending: Option<PendingEnd>,
}

impl EndState {
    pub(crate) fn new(umoney0: u32) -> Self {
        Self {
            umoney0,
            ..Self::default()
        }
    }
}

/// C `more_experienced(exper, rexp)` (exper.c): `u.uexp += exper` and
/// `u.urexp += 4 * exper + rexp`, capped instead of wrapping.
pub(crate) fn more_experienced(progress: &mut HeroProgress, exper: u64, rexp: i64) {
    progress.exp = progress.exp.saturating_add(exper);
    let rexpincr = i64::try_from(exper).unwrap_or(i64::MAX).saturating_mul(4);
    progress.urexp = progress.urexp.saturating_add(rexpincr.saturating_add(rexp));
}

/// C `done`'s killer defaults (end.c).
fn done_killer(how: EndHow, mut killer: Killer) -> Killer {
    if how == EndHow::Ascended || (killer.name.is_empty() && how == EndHow::Genocided) {
        killer.format = KillerFormat::NoKillerPrefix;
    }
    if killer.name.is_empty() && matches!(how, EndHow::Starving | EndHow::Burning) {
        killer.format = KillerFormat::KilledBy;
    }
    if killer.name.is_empty() || how >= EndHow::Panicked {
        killer.name = Messages::death_name(how as usize).into();
    }
    killer
}

fn say(events: &mut Vec<GameEvent>, text: &str) {
    events.push(GameEvent::LogMessage { text: text.into() });
}

impl SimulationWorld {
    /// C `done(how)` (end.c): fills in the killer, zeroes HP for a death,
    /// lets a worn amulet of life saving save the hero (`savelife`), and
    /// otherwise ends the game with `really_done`'s score. Does nothing once
    /// the game has ended.
    // decided: C goes on with "You are a very tricky wizard, it seems." in the debug mode, and
    // logs a trickery's reason: bones in the debug mode, C's developers
    pub fn end_game(&mut self, how: EndHow, killer: Killer) -> Vec<GameEvent> {
        let mut events = Vec::new();
        if self.ending.game.is_some() {
            return events;
        }
        let killer = done_killer(how, killer);
        if how < EndHow::Panicked {
            self.ending.umortality += 1;
            self.zero_hero_hp();
        }
        if how <= EndHow::Genocided && self.lifesaved() {
            self.use_up_lifesaver(how, &mut events);
            if how != EndHow::Genocided {
                self.livelog_death_averted(&killer, how);
                return events;
            }
            say(&mut events, Messages::still_genocided(self.locale));
        }
        if !self.done_asks(how, &killer, &mut events) {
            self.done_for_good(how, killer, &mut events);
        }
        events
    }

    /// `really_done` with what the chronicle says of it.
    fn done_for_good(&mut self, how: EndHow, killer: Killer, events: &mut Vec<GameEvent>) {
        self.really_done(how, killer, events);
        self.livelog_end();
    }

    /// How the game ended, once it has; not while she is still asked "Die?".
    pub fn game_end(&self) -> Option<&GameEnd> {
        self.ending.game.as_ref().filter(|_| !self.asks_die())
    }

    /// The end as C's `formatkiller` tells it: "killed by a jackal".
    pub fn killer_text(&self) -> Option<String> {
        let end = self.ending.game.as_ref()?;
        let text = end.killer.text(end.how, self.locale);
        Some(self.pack_named(text, self.locale))
    }

    /// C `u.urexp`: the score so far; once the game has ended, the points.
    pub fn score_experience(&self) -> i64 {
        self.progress.urexp
    }

    /// C `mvitals[].died` by species in C's `mons[]` order: (name, count).
    pub fn vanquished(&self) -> Vec<(String, u32)> {
        let named = |(id, n): (&MonsterSpeciesId, &u8)| {
            let def = self.ruleset.monster_by_id(*id)?;
            Some((def.name.clone(), u32::from(*n)))
        };
        self.ending.died.iter().filter_map(named).collect()
    }

    /// The number C shows for the hero's level (`In_quest(&u.uz) ?
    /// dunlev(&u.uz) : depth(&u.uz)`).
    pub fn shown_level(&self) -> i32 {
        match self.In_quest(self.u_uz()) {
            true => self.dunlev() as i32,
            false => self.cur_depth(),
        }
    }

    /// C `deepest_lev_reached(FALSE)` over the levels the hero has been on
    /// (this one and the cached ones): the depth below the surface, not the
    /// number in the branch.
    pub fn deepest_level(&self) -> i32 {
        self.dungeon.deepest_lev_reached(false)
    }

    /// C `done_in_by(mtmp, how)` (end.c): "You die..." (or "You turn to
    /// stone...") with the monster as the killer (`done_in_by_killer`).
    pub(crate) fn done_in_by(
        &mut self,
        mon: &ActorRecord,
        how: EndHow,
        events: &mut Vec<GameEvent>,
    ) {
        if self.ending.game.is_some() {
            return;
        }
        let line = if how == EndHow::Stoning {
            Messages::petrification_death(self.locale)
        } else {
            Messages::you_die(self.locale)
        };
        say(events, line);
        let killer = self.done_in_by_killer(mon);
        self.fix_multi_reason_for(mon.mon.m_id);
        self.killer_raises(mon);
        events.extend(self.end_game(how, killer));
    }

    /// C `losehp(n, knam, k_format)` (hack.c) through `damage_hero`: at
    /// death "You die..." and `done(DIED)`. Returns whether the game ended.
    pub(crate) fn losehp(&mut self, n: i32, killer: Killer, events: &mut Vec<GameEvent>) -> bool {
        self.end_running(true);
        if n > 0 && self.ending.game.is_none() {
            events.push(GameEvent::HeroHurt);
        }
        let form = self.hero.upolyd();
        if self.ending.game.is_none() && self.damage_hero(n, true, events) {
            self.say_urgent(events, Messages::you_die(self.locale));
            events.extend(self.end_game(EndHow::Died, killer));
        } else if n > 0 && self.ending.game.is_none() {
            self.wails_when_low(form, events);
        }
        self.ending.game.is_some()
    }

    /// C `losexp(drainer)` at level 1 (exper.c): `done(DIED)`, "killed by
    /// <drainer>". Returns whether the game ended (not when life-saved).
    pub(crate) fn drained_to_death(&mut self, drainer: &str, events: &mut Vec<GameEvent>) -> bool {
        events.extend(self.end_game(EndHow::Died, Killer::by(drainer)));
        self.ending.game.is_some()
    }

    /// C `poisoned`'s killer (attrib.c): a unique monster is "the X" (unless
    /// its name is a proper name) with `KILLED_BY`, as is a name with its own
    /// article; anything else is `KILLED_BY_AN`.
    pub(crate) fn poison_killer(&self, pkiller: &str) -> Killer {
        let lower = pkiller.to_ascii_lowercase();
        let has_article = ["the ", "an ", "a "].iter().any(|a| lower.starts_with(a));
        match self.ruleset.monster(pkiller) {
            Some(d) if d.is_unique && !nethacked_data::mondata::type_is_pname(d) => {
                Killer::by(format!("the {pkiller}"))
            }
            Some(d) if d.is_unique => Killer::by(pkiller),
            _ if has_article => Killer::by(pkiller),
            _ => Killer::an(pkiller),
        }
    }

    /// C `poisoned`'s fatal end (attrib.c): `done(POISONING)`, or `DIED`
    /// when the killer already says "poison". Returns whether the game ended.
    pub(crate) fn poisoned_to_death(&mut self, pkiller: &str, events: &mut Vec<GameEvent>) -> bool {
        let how = if pkiller.to_ascii_lowercase().contains("poison") {
            EndHow::Died
        } else {
            EndHow::Poisoning
        };
        let killer = self.poison_killer(pkiller);
        events.extend(self.end_game(how, killer));
        self.ending.game.is_some()
    }

    /// `GameEvent::Victory`, then `done(ASCENDED)`.
    pub(crate) fn ascend(&mut self, events: &mut Vec<GameEvent>) {
        events.push(GameEvent::Victory);
        events.extend(self.end_game(EndHow::Ascended, Killer::default()));
    }

    /// C `done`: `u.uhp = u.mh = 0` for a death.
    fn zero_hero_hp(&mut self) {
        if let Some(p) = self.arena.actors.get_mut(self.player_id) {
            p.hp = 0;
            p.is_dead = true;
        }
        self.hero.base_hp = 0;
        self.hero.mh = 0;
    }
}
