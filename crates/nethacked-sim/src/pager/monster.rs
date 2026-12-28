//! What `;` says of a square with a creature (C pager.c `look_at_monster`,
//! `mhidden_description` and the monster branches of `lookat`): its name and
//! state, and how the hero perceives it.

use nethacked_arena::{ActorId, MApType};
use nethacked_data::coynames::COYNAMES;
use nethacked_data::mondata::{ceiling_hider, digests, hides_under, is_hider};
use nethacked_data::{MonsterDef, MonsterSpeciesId as M};
use nethacked_dungeon::{Posed, Shown as Imagined};
use nethacked_i18n::monnam::look::{Attitude, Held, Hidden, MonsterLook, SeenBy, Still};
use nethacked_i18n::monnam::{distant_monnam, mon_nam, x_monnam, Article};
use nethacked_i18n::{an, objnam, Messages};
use nethacked_types::{Alignment, Coord, Locale, TrapType};

use super::ObjGlyph;
use crate::makemon::STRAT_WAITMASK;
use crate::mdeath::sticks;
use crate::memory::played_otyp;
use crate::mturn::swap::tame;
use crate::sight::{
    MONSEEN_DETECT, MONSEEN_INFRAVIS, MONSEEN_NORMAL, MONSEEN_SEEINVIS, MONSEEN_TELEPAT,
    MONSEEN_WARNMON, MONSEEN_XRAYVIS,
};
use crate::uhitm::Shown;
use crate::world::SimulationWorld;

/// C `AM_CHAOTIC`, `AM_NEUTRAL`, `AM_LAWFUL`, `AM_MASK` and `AM_SANCTUM`
/// (align.h): the bits of an altar's mask.
pub(crate) const AM_CHAOTIC: i32 = 0x01;
pub(crate) const AM_NEUTRAL: i32 = 0x02;
pub(crate) const AM_LAWFUL: i32 = 0x04;
pub(crate) const AM_MASK: i32 = 0x07;
const AM_SANCTUM: i32 = 0x10;

impl SimulationWorld {
    /// What a mimic poses as on the map: the disguise and its C index (a map
    /// symbol, an `otyp`, a species). `None` where the map draws the monster
    /// itself, also for a mimic she senses, or what lies at its square, as
    /// for a mimic she does not see (C `PHYSICALLY_SEEN`).
    // C: display.c display_monster (`sensed`), display.h glyph_at
    pub fn disguise_shown(&self, mon: ActorId) -> Option<(MApType, u32)> {
        let m = &self.arena.actors[mon];
        let look = m.mon.mappearance;
        match self.glyph_at(m.coord) {
            // its own pose, not one that another mimic left there
            Shown::Posed(Posed::Furniture(sym)) => (m.mon.m_ap_type == MApType::Furniture
                && sym == look)
                .then_some((MApType::Furniture, look)),
            Shown::Posed(Posed::Object { otyp, .. }) => (m.mon.m_ap_type == MApType::Object
                && otyp == played_otyp(look))
            .then_some((MApType::Object, otyp)),
            Shown::Monster(Some(_)) => Some((MApType::Monster, look)),
            _ => None,
        }
    }

    /// The god of the altar a mimic poses as, and whether it is a high altar:
    /// C `Amask2align(altarmask_at(x, y) & AM_MASK)` and `AM_SANCTUM`, of
    /// the mimic's `MCORPSENM`; unaligned without one.
    // C: pray.c altarmask_at; align.h Amask2align
    pub fn mimic_altar(&self, mon: ActorId) -> (Alignment, bool) {
        let amsk = self.arena.actors[mon].mon.mcorpsenm.unwrap_or(0);
        let align = match amsk & AM_MASK {
            AM_CHAOTIC => Alignment::Chaotic,
            AM_NEUTRAL => Alignment::Neutral,
            AM_LAWFUL => Alignment::Lawful,
            // not modelled: a mask of two gods, which set_mimic_sym never makes
            _ => Alignment::Unaligned,
        };
        (align, amsk & AM_SANCTUM != 0)
    }

    /// C `lookat(x, y, buf, monbuf)` of a square that shows a creature other
    /// than the hero: what `;` says of it, and how she perceives it ("" by
    /// sight alone). `None` for any other square, which the caller names.
    // C: part of `lookat` (pager.c)
    pub fn lookat_creature(&mut self, at: Coord) -> Option<(String, String)> {
        if at == self.hero_coord() && self.canspotself() {
            return None; // C self_lookat
        }
        let loc = self.locale;
        if self.plight.uswallow {
            let engulfer = self.plight.ustuck?;
            let who = mon_nam(&self.monster_view(engulfer), loc);
            return Some((Messages::interior_of(&who, loc), String::new()));
        }
        let imagined = self.imagined_at(at);
        let text = match self.glyph_at(at) {
            // she takes a statue for a monster, or a mimic that plays one
            Shown::Object(_) | Shown::Posed(_)
                if matches!(imagined, Some(Imagined::Monster { .. })) =>
            {
                match self.m_at(at) {
                    Some(mon) => return Some(self.look_at_monster(mon, at)),
                    None => self.display.source().rndmonnam().text,
                }
            }
            Shown::Monster(_) => match self.m_at(at) {
                Some(mon) => return Some(self.look_at_monster(mon, at)),
                None => String::new(),
            },
            Shown::Warning => {
                let mon = self.m_at(at);
                let level = match imagined {
                    Some(Imagined::Warning(level)) => level.into(),
                    _ => mon.map_or(0, |mon| self.warning_of(&self.arena.actors[mon])),
                };
                Messages::warning_explain(level, loc).into()
            }
            Shown::Invisible => Messages::unseen_creature_mark(loc).into(),
            _ => return None,
        };
        Some((text, String::new()))
    }

    /// C `look_at_monster(buf, monbuf, mtmp, x, y)`: what `;` says of `mon`
    /// at `at`, and how the hero perceives it ("" by sight alone). She
    /// learns the trap that holds a monster she sees.
    // C: pager.c look_at_monster
    pub fn look_at_monster(&mut self, mon: ActorId, at: Coord) -> (String, String) {
        let accurate = !self.hallucination();
        let loc = self.locale;
        let m = &self.arena.actors[mon];
        let attitude = match (accurate, tame(m), m.is_peaceful) {
            (true, true, _) => Attitude::Tame,
            (true, false, true) => Attitude::Peaceful,
            _ => Attitude::Neither,
        };
        let still = if m.mon.mfrozen != 0 {
            Some(Still::CantMove)
        } else if m.mon.msleeping {
            Some(Still::Asleep)
        } else {
            (m.mon.mstrategy & STRAT_WAITMASK != 0).then_some(Still::Meditating)
        };
        // C asks `mhidden_description` only of one that hides or is looked at in a cloud
        let hides = m.mon.mundetected
            || m.mon.m_ap_type != MApType::Nothing
            || self.visible_region_at(at).is_some();
        let name = match accurate && self.mdat(mon).is_some_and(|d| d.id == Some(M::COYOTE)) {
            true => self.coyotename(mon),
            false => distant_monnam(&self.monster_view(mon), Article::None, loc),
        };
        let look = MonsterLook {
            tail: (m.coord != at).then_some(m.mon.isshk && accurate),
            attitude,
            name,
            held: self.held(mon),
            still,
            leashed: m.mon.mleashed,
            in_cloud: self.cloud_at(m.coord).filter(|_| hides),
            trapped_in: self.trapped_in(mon),
            hidden: self.mhidden_description(mon),
        };
        let seen = Messages::seen_by(&self.how_seen(mon), loc);
        (Messages::look_at_monster(&look, loc), seen)
    }

    /// C `coyotename(mtmp, buf)`: "coyote - Eatius Birdius", the nemesis of the road runner;
    /// a cancelled one has its true name.
    // C: do_name.c coyotename
    fn coyotename(&self, mon: ActorId) -> String {
        let [mocks @ .., latrans] = &COYNAMES;
        let m = &self.arena.actors[mon];
        let latin = match m.is_cancelled {
            true => latrans,
            false => mocks[m.mon.m_id as usize % mocks.len()],
        };
        let who = x_monnam(
            &self.monster_view(mon),
            Article::None,
            None,
            0,
            true,
            self.locale,
        );
        format!("{who} - {latin}")
    }

    /// Who holds whom, when `mon` is C's `u.ustuck`.
    // C: part of `look_at_monster` (pager.c)
    fn held(&self, mon: ActorId) -> Option<Held> {
        if self.plight.ustuck != Some(mon) {
            return None;
        }
        let def = self.ruleset.monster_for_actor(&self.arena.actors[mon]);
        let sticky = self.hero.upolyd() && self.youmonst_data().is_some_and(sticks);
        let swallowed = self.plight.uswallow || self.plight.save_uswallow; // monster detection
        Some(match swallowed {
            true if def.is_some_and(digests) => Held::Swallowing,
            true => Held::Engulfing,
            false if sticky => Held::BeingHeld,
            false => Held::HoldingYou,
        })
    }

    /// The trap that holds `mon` where the hero sees it, which she now knows
    /// (C `t->tseen = 1`).
    // C: part of `look_at_monster` (pager.c)
    fn trapped_in(&mut self, mon: ActorId) -> Option<String> {
        let m = &self.arena.actors[mon];
        let at = m.coord;
        if !m.mon.mtrapped || !self.cansee(at) {
            return None;
        }
        let tt = self.trap_at(at)?;
        // C is_pit: PIT or SPIKED_PIT
        let holds = [
            TrapType::BearTrap,
            TrapType::Pit,
            TrapType::SpikedPit,
            TrapType::Web,
        ];
        if !holds.contains(&tt) {
            return None;
        }
        let trap = self.level.traps.get_mut(&at);
        if let Some(trap) = trap.filter(|t| !t.tseen) {
            trap.tseen = true;
        }
        Some(self.trapname(tt))
    }

    /// C `mhidden_description(mon, MHID_PREFIX | MHID_ARTICLE | MHID_REGION)`
    /// of a monster the hero sees as itself: what it plays or where it hides.
    /// Its cloud is `MonsterLook::in_cloud`.
    // C: pager.c mhidden_description
    pub(crate) fn mhidden_description(&mut self, mon: ActorId) -> Option<Hidden> {
        let m = &self.arena.actors[mon];
        let at = m.coord;
        match m.mon.m_ap_type {
            MApType::Object if self.hallucination() => {
                return Some(Hidden::Mimicking(self.imagined_disguise(at)))
            }
            // C's remembered glyph, which is no object
            MApType::Object if !self.remembers_an_object(at) => {
                return Some(Hidden::Mimicking(Messages::something(self.locale).into()))
            }
            MApType::Furniture | MApType::Object => {
                return Some(Hidden::Mimicking(self.disguise(mon)))
            }
            // C prints its species only with MHID_ALTMON
            MApType::Monster => return None,
            MApType::Nothing if !m.mon.mundetected => return None,
            MApType::Nothing => {}
        }
        let def = self.ruleset.monster_for_actor(m);
        Some(match def {
            Some(d) if hides_under(d) => Hidden::Under(self.remembered_object_name(at)),
            Some(d) => self.hidden_openly(d, at),
            None => Hidden::Hiding,
        })
    }

    /// Where a hidden creature that hides under no object is.
    // C: part of `mhidden_description` (pager.c)
    pub(super) fn hidden_openly(&self, def: &MonsterDef, at: Coord) -> Hidden {
        if is_hider(def) {
            Hidden::On((!ceiling_hider(def)).then(|| self.surface(at)))
        } else if def.glyph == ';' && self.is_pool(at) {
            Hidden::MurkyWater // S_EEL
        } else {
            Hidden::Hiding
        }
    }

    /// What a mimic at `at` plays to a hallucinating hero: the object that
    /// she remembers there, a random one if she has seen the mimic so, else
    /// what she took it for before; "something" if none.
    // C: part of `mhidden_description` (pager.c)
    fn imagined_disguise(&mut self, at: Coord) -> String {
        let glyph = match self.level.imagined_objects.get(&at).copied() {
            Some(shown) => self.glyph_object(shown),
            None => self.remembered_pose(at).and_then(|p| self.posed_object(p)),
        };
        match glyph {
            Some(glyph) => self.name_from_map(glyph, at),
            None => Messages::something(self.locale).into(),
        }
    }

    /// The hero remembers an object at `at`, or what played one there.
    // C: glyph_is_object of `levl[x][y].glyph` (display.h)
    fn remembers_an_object(&self, at: Coord) -> bool {
        let saw = self.level.last_seen.get(&at);
        saw.is_some_and(|saw| saw.object.is_some())
    }

    /// The simple name of the object the hero remembers at `at`, made for
    /// the name when it is not there, with "a" for one.
    // C: part of `mhidden_description` (pager.c), objfrommap
    fn remembered_object_name(&mut self, at: Coord) -> Option<String> {
        let glyph = self.remembered_object(at)?;
        Some(self.name_from_map(glyph, at))
    }

    /// The simple name of the object that `glyph` stands for, with "a" for one.
    // C: part of `mhidden_description` (pager.c), objfrommap
    pub(super) fn name_from_map(&mut self, glyph: ObjGlyph, at: Coord) -> String {
        let obj = self.object_from_map(glyph, at);
        let name = objnam::simpleonames(&obj.view, self.locale);
        match (self.locale, obj.view.quan) {
            (Locale::En, 1) => an(&name),
            _ => name,
        }
    }

    /// C `look_at_monster`'s `monbuf`: the ways the hero perceives `mon`,
    /// none when by normal vision alone (pager.c:485-552).
    // C: part of `look_at_monster` (pager.c)
    fn how_seen(&self, mon: ActorId) -> Vec<SeenBy> {
        let mut how = self.howmonseen(&self.arena.actors[mon]);
        if how == 0 || how == MONSEEN_NORMAL {
            return Vec::new();
        }
        let ways = [
            (MONSEEN_NORMAL, SeenBy::Normal),
            (MONSEEN_SEEINVIS, SeenBy::SeeInvisible),
            (MONSEEN_INFRAVIS, SeenBy::Infravision),
            (MONSEEN_TELEPAT, SeenBy::Telepathy),
            (MONSEEN_XRAYVIS, SeenBy::Astral),
            (MONSEEN_DETECT, SeenBy::Detection),
        ];
        let mut seen = Vec::new();
        for (bit, way) in ways {
            if how & bit != 0 {
                seen.push(way);
                how &= !bit;
            }
        }
        if how & MONSEEN_WARNMON != 0 {
            seen.push(match self.hallucination() {
                true => SeenBy::Paranoid,
                false => SeenBy::WarnedOf(self.warned_of_whom(mon)),
            });
            how &= !MONSEEN_WARNMON;
        }
        if how != 0 {
            seen.push(SeenBy::Unknown(how)); // C impossible()
        }
        seen
    }

    /// The kind of monsters that she is warned of when she senses `mon`.
    // C: part of `look_at_monster` (pager.c)
    fn warned_of_whom(&self, mon: ActorId) -> String {
        use nethacked_data::mflags::{M2_DEMON, M2_ELF, M2_HUMAN, M2_ORC};
        let of = self.mdat(mon).map_or(0, |d| d.flags2 & self.warned_kinds());
        let kinds = [
            (M2_HUMAN, "human"),
            (M2_ELF, "elf"),
            (M2_ORC, "orc"),
            (M2_DEMON, "demon"),
        ];
        let kind = kinds.into_iter().find(|(m2, _)| of & m2 != 0);
        kind.map_or_else(|| self.monster_view(mon).name, |(_, who)| who.to_string())
    }
}
