//! The status lines (C `botl.c do_statusline1`, `do_statusline2`): the
//! classic two lines and the fields they show.
//!
//! Gaps: a polymorphed hero keeps her own title, HP and `Xp` (C shows the
//! form's name, HP and `HD`); the quest's `Home n` and the endgame's plane
//! names show as `Dlvl`. `FoodPois`, `TermIll` and `Grab` are C's default
//! conditions of the attacks (`Held` and `UHold` are `opt_in` there, off).

use nethacked_core::nutrition::HungerState;
use nethacked_data::roles::role_stats;
use nethacked_data::Prop;
use nethacked_i18n::{t_align, t_monster, LevelPlace, Messages};
use nethacked_sim::{attr_text, Attr, SimulationWorld};
use nethacked_types::{Alignment, BranchId, Locale};
use serde::{Deserialize, Serialize};

use crate::rip::dnum;
use crate::session::AgentSession;

mod lines;
pub(crate) use lines::classic_lines;
pub use lines::{BarSpan, StatusLines};

/// The hero's status, as C's status lines show it; texts are localized.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Status {
    /// "Hero the Stripling" (C `do_statusline1`).
    pub title: String,
    /// `attr_text(a, acurr(a))`, indexed by `Attr::index()` (C `A_STR`..`A_CHA`).
    pub attrs: [String; 6],
    pub align: String,
    /// "Dlvl:1" (C `describe_level`).
    pub dlvl: String,
    pub gold: i64,
    pub hp: i32,
    pub hpmax: i32,
    pub pw: i32,
    pub pwmax: i32,
    pub ac: i32,
    pub xl: u32,
    /// C `mons[u.umonnum].mlevel` while she has another form: shown as
    /// "HD:" instead of "Xp:".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hd: Option<u32>,
    pub exp: i64,
    pub turn: u64,
    /// C `hu_stat[u.uhs]`; empty when not hungry.
    pub hunger: String,
    /// C `enc_stat[near_capacity()]`; empty when unencumbered.
    pub encumbrance: String,
    /// The other conditions C shows, in C's order (`Stone`, `Blind`, ...).
    pub conditions: Vec<String>,
    /// `weaponstatus`: "Sword" (C `weapon_status`); none while the option is off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weapon: Option<String>,
    /// `armorstatus`: "GCAH" (C `armor_status`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub armor: Option<String>,
    /// `terrainstatus`: "Floor" (C `classify_terrain`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terrain: Option<String>,
    /// `showvers`, as `versinfo` has it (C `status_version`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// `hitpointbar`: how much of the title the bar takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hp_bar: Option<HpBar>,
}

/// The bar of the hit points, which C draws over the title.
// C: wintty.c tty_status_update, `hpbar_percent` and `hpbar_crit_hp`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HpBar {
    /// From 0 to 100.
    pub percent: u8,
    /// C `critically_low_hp(TRUE)`: the bar warns, whatever its length.
    pub critical: bool,
}

// C: botl.c percentage
fn hp_bar(w: &SimulationWorld, hp: i32, hpmax: i32) -> HpBar {
    let percent = match i64::from(hp.max(0)) * 100 / i64::from(hpmax.max(1)) {
        0 if hp > 0 => 1,
        percent => percent.min(100),
    };
    HpBar {
        percent: percent as u8,
        critical: w.critically_low_hp(true),
    }
}

/// C `BOTL_NSIZ`: the longest name the first line shows.
const BOTL_NSIZ: usize = 16;

impl AgentSession {
    /// The hero's status (C `botl.c`).
    pub fn status(&self) -> Status {
        status_of(self.world())
    }

    /// C's classic two status lines, fitted to `width` columns: `show_time`
    /// is C's `time` option (`T:`), `show_exp` its `showexp` (`Xp:1/0`).
    pub fn status_lines(&self, width: usize, show_time: bool, show_exp: bool) -> [String; 2] {
        lines::classic_lines(self.world(), width, show_time, show_exp)
    }

    /// The status as the screen shows it: two lines, or three under
    /// `statuslines:3`, with the fields and the bar the options of `O` ask.
    pub fn screen_status(&self, width: usize, show_time: bool, show_exp: bool) -> StatusLines {
        lines::screen_lines(self.world(), width, show_time, show_exp)
    }
}

pub(crate) fn status_of(w: &SimulationWorld) -> Status {
    let loc = w.locale;
    let hero = w.arena.actors.get(w.player_id);
    let (hp, hpmax, ac, xl) = hero.map_or((0, 0, 10, 1), |p| (p.hp, p.max_hp, p.ac, p.level));
    let align = hero.map_or(Alignment::Neutral, |p| p.alignment);
    let (fatal, others) = conditions(w);
    let word = |c| Messages::status_condition(c, w.hero_female(), loc);
    let shows = &w.options.screen;
    let (hp, hpmax) = [hp, hpmax]
        .map(|n| i32::try_from(n).unwrap_or(i32::MAX))
        .into();
    Status {
        title: title(w),
        attrs: Attr::ALL.map(|a| attr_text(a, w.acurr(a))),
        align: t_align(align, loc).into(),
        dlvl: describe_level(w).trim_end().into(),
        gold: i64::from(w.player_gold),
        hp,
        hpmax,
        pw: i32::try_from(w.player_pw).unwrap_or(i32::MAX),
        pwmax: i32::try_from(w.player_max_pw).unwrap_or(i32::MAX),
        ac,
        xl,
        hd: w.form_shown().map(|(_, level)| level),
        exp: i64::try_from(w.progress.exp).unwrap_or(i64::MAX),
        turn: w.scheduler.turn,
        hunger: hunger(w).map_or_else(String::new, word),
        encumbrance: encumbrance(w).map_or_else(String::new, word),
        conditions: fatal.into_iter().chain(others).map(word).collect(),
        weapon: shows.weaponstatus.then(|| w.weapon_status()),
        armor: shows.armorstatus.then(|| w.armor_status()),
        terrain: shows.terrainstatus.then(|| w.terrain_status()),
        version: shows.showvers.then(|| w.status_version(false)),
        hp_bar: shows.hitpointbar.then(|| hp_bar(w, hp, hpmax)),
    }
}

/// The conditions the core tracks, by C's word, in C's order: the fatal
/// ones (shown before hunger and burden) and the others.
pub(crate) fn conditions(w: &SimulationWorld) -> (Vec<&'static str>, Vec<&'static str>) {
    let a = &w.hero.afflictions;
    let t = &a.transient;
    let (blind, lev) = (w.blind(), w.levitation());
    let pick = |list: &[(bool, &'static str)]| {
        list.iter().filter(|(on, _)| *on).map(|(_, c)| *c).collect()
    };
    // C `Sick` with `u.usick_type`: SICK_VOMITABLE 1, SICK_NONVOMITABLE 2
    let sick = if w.uprop(Prop::Sick).intrinsic != 0 {
        w.plight.usick_type
    } else {
        0
    };
    let fatal = pick(&[
        (a.petrification.is_some(), "Stone"),
        (a.sliming.is_some(), "Slime"),
        (w.strangled(), "Strngl"),
        (sick & 1 != 0, "FoodPois"),
        (sick & 2 != 0, "TermIll"),
    ]);
    let others = pick(&[
        (blind, "Blind"),
        (w.deaf(), "Deaf"),
        (w.stunned(), "Stun"),
        (t.confused > 0, "Conf"),
        (w.hallucination(), "Hallu"),
        (lev, "Lev"),
        (w.flying(), "Fly"),
        (w.hero.mount.is_some(), "Ride"),
        (grabbed(w), "Grab"),
    ]);
    (fatal, others)
}

/// C `botl.c bot` `bl_grab`: held, not engulfed, by a sea monster (`S_EEL`,
/// shown as `;`). A hero in a form that sticks holds, and is not grabbed.
fn grabbed(w: &SimulationWorld) -> bool {
    let holder = (w.plight.ustuck).filter(|_| !w.plight.uswallow && !w.hero_sticks());
    holder
        .and_then(|id| w.arena.actors.get(id))
        .and_then(|m| w.ruleset.monster_for_actor(m))
        .is_some_and(|d| d.glyph == ';')
}

/// C `hu_stat[u.uhs]`, unless not hungry.
fn hunger(w: &SimulationWorld) -> Option<&'static str> {
    Some(match w.hunger_state() {
        HungerState::Satiated => "Satiated",
        HungerState::Normal => return None,
        HungerState::Hungry => "Hungry",
        HungerState::Weak => "Weak",
        HungerState::Fainting => "Fainting",
        HungerState::Fainted => "Fainted",
        HungerState::Starved => "Starved",
    })
}

/// C `enc_stat[near_capacity()]`, unless unencumbered.
fn encumbrance(w: &SimulationWorld) -> Option<&'static str> {
    use nethacked_core::inventory::EncumbranceTier as E;
    Some(match w.hero_encumbrance() {
        E::Unencumbered => return None,
        E::Burdened => "Burdened",
        E::Stressed => "Stressed",
        E::Strained => "Strained",
        E::Overtaxed => "Overtaxed",
        E::Overloaded => "Overloaded",
    })
}

/// C `do_statusline1`: the name, its first letter upper-cased and cut to
/// `BOTL_NSIZ`, then the rank title.
fn title(w: &SimulationWorld) -> String {
    let hero = w.arena.actors.get(w.player_id);
    let name: String = hero
        .map_or("", |p| p.name.as_str())
        .chars()
        .take(BOTL_NSIZ)
        .collect();
    let mut chars = name.chars();
    let name = match chars.next() {
        Some(c) if c.is_ascii_lowercase() => c.to_ascii_uppercase().to_string() + chars.as_str(),
        _ => name,
    };
    let rank = match w.form_shown() {
        Some((form, _)) => capitalized(&t_monster(form, w.locale)),
        None => Messages::rank_title_by(w.rank(), w.hero_female(), w.locale),
    };
    Messages::status_title(&name, &rank, w.locale)
}

/// Each word with a capital, as C writes the form's name.
// C: botl.c do_statusline1
fn capitalized(name: &str) -> String {
    let word = |w: &str| {
        let mut chars = w.chars();
        let first = chars.next().map(|c| c.to_uppercase().to_string());
        first.unwrap_or_default() + chars.as_str()
    };
    name.split(' ').map(word).collect::<Vec<_>>().join(" ")
}

/// C `max_rank_sz`: the longest rank title of the hero's role, either gender.
fn max_rank_len(w: &SimulationWorld, loc: Locale) -> usize {
    let ranks = role_stats(w.role_name()).map_or(&[][..], |r| &r.ranks[..]);
    let titles = ranks.iter().flat_map(|r| {
        let female = r.female.unwrap_or(r.male);
        [(r.male, false), (female, true)]
    });
    let lens = titles.map(|(t, f)| Messages::rank_title_by(t, f, loc).chars().count());
    lens.max().unwrap_or(0)
}

/// C `describe_level(buf, 1)`: "Dlvl:%-2d", "Home %d" in the quest, the
/// element or the Astral Plane, Fort Ludios by its name.
// C: botl.c describe_level
fn describe_level(w: &SimulationWorld) -> String {
    let loc = w.locale;
    let depth = w.depth(w.u_uz());
    let place = match w.current_branch {
        BranchId::FortLudios => {
            LevelPlace::Knox(Messages::dungeon_name(dnum(w.current_branch), loc))
        }
        BranchId::Quest => LevelPlace::Home(w.shown_level(), None),
        BranchId::ElementalPlanes => LevelPlace::Plane { depth, short: true },
        BranchId::Tutorial => LevelPlace::Tutorial(depth),
        _ => LevelPlace::Level(depth, None),
    };
    Messages::status_level(place, loc)
}
