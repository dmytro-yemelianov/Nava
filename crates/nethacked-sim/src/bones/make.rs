//! What a dead hero leaves: the level of her death as a later game may find it. Her
//! things are in [`super::things`].

use nethacked_arena::{ActorId, ActorRecord, ActorSex, DLevel, EBones, ItemId, ItemLocation};
use nethacked_data::props::intrinsic::INTRINSIC;
use nethacked_data::roles::race_stats;
use nethacked_data::{ItemKindId as K, MonsterSound, MonsterSpeciesId as M, Prop};
use nethacked_dungeon::level::Cemetery;
use nethacked_dungeon::room::{rtype::DELPHI, MAXNROFROOMS, MAX_SUBROOMS, ROOMOFFSET};
use nethacked_types::{Alignment, Coord, Locale, TrapType};

use super::BonesBody;
use crate::calendar::yyyymmddhhmmss;
use crate::end::{EndHow, GraveArise};
use crate::events::GameEvent;
use crate::mgear::props::res_to_mr;
use crate::mon_types::MmFlags;
use crate::monmove::lined::M_SEEN_NOTHING;
use crate::object_timers::ObjectTimerTarget;
use crate::steed::Dismount;
use crate::world::{SimulationWorld, StoredLevel};

/// C `sizeof cemetery.how` (rm.h).
const HOW_SIZ: usize = 101;

/// C's `filecode` of a role, a race, a gender or an alignment (role.c): its first three
/// letters, the first one large.
// C: role.c roles, races, genders, aligns
fn filecode(name: &str) -> String {
    let mut letters = name.chars().take(3);
    let first = letters.next().map(|c| c.to_ascii_uppercase());
    first.into_iter().chain(letters).collect()
}

/// C `unhideable_trap(ttyp)`: a trap that is seen from the start.
// C: trap.h unhideable_trap
fn unhideable_trap(ttyp: TrapType) -> bool {
    ttyp == TrapType::Hole
}

impl SimulationWorld {
    /// C `no_bones_level(lev)`: a level that never has bones.
    // C: bones.c no_bones_level
    pub(super) fn no_bones_level(&self, lev: DLevel) -> bool {
        // C's `gs.save_dlevel` is never set
        self.Is_special(lev).is_some_and(|s| s.boneid == 0)
            || self.dungeon.def(lev).boneid == 0
            // no bones on the last or multiway branch levels (level 1 isn't multiway)
            || self.dungeon.is_botlevel(lev)
            || (self.Is_branchlev(lev).is_some() && lev.dlevel > 1)
            // no bones in the invocation level
            || self.dungeon.invocation_lev(lev)
    }

    /// C `can_make_bones()`: whether a hero who dies here leaves bones.
    // decided: bones in the debug mode: it makes none, but draws as C does
    // C: bones.c can_make_bones
    pub(crate) fn can_make_bones(&mut self) -> bool {
        let uz = self.u_uz();
        let ledger = self.ledger_no(uz);
        if !self.options.bones || ledger <= 0 || ledger > i32::from(self.maxledgerno()) {
            return false;
        }
        if self.no_bones_level(uz) || self.plight.uswallow {
            return false;
        }
        // no bones on non-branches with portals
        let portal = |t: &nethacked_types::TrapRecord| t.trap_type == TrapType::MagicPortal;
        if self.Is_branchlev(uz).is_none() && self.level.traps.values().any(portal) {
            return false;
        }
        let depth = self.depth(uz);
        // fewer ghosts on low levels
        if depth <= 0 || self.rn2(1 + (depth as u32 >> 2)) == 0 {
            return false;
        }
        // don't let multiple restarts generate multiple copies of objects in bones files
        !self.discover() && !self.wizard()
    }

    /// C `fixuporacle(oracle)`: the Oracle is back in her room, and her room is Delphi
    /// again; false when she is on the wrong level.
    // C: bones.c fixuporacle
    fn fixuporacle(&mut self, oracle: ActorId, events: &mut Vec<GameEvent>) -> bool {
        if !self.at_level(self.dungeon.topology.oracle_level) {
            return false;
        }
        self.arena.actors[oracle].is_peaceful = true; // toward the next character
        let room_of = |w: &Self| {
            let roomno = w.level.roomno(w.arena.actors[oracle].coord);
            roomno.checked_sub(ROOMOFFSET).map(usize::from)
        };
        let mut o_ridx = room_of(self);
        if o_ridx.and_then(|i| self.level.room(i)).map(|r| r.rtype) == Some(DELPHI) {
            return true;
        }
        // she isn't in Delphi: the hero entered it, or she was moved out, or both
        let all = 0..=MAXNROFROOMS + MAX_SUBROOMS;
        let delphi = |i: &usize| (self.level.room(*i)).is_some_and(|r| r.orig_rtype == DELPHI);
        let Some(ridx) = all.into_iter().find(delphi) else {
            return true;
        };
        let room = self.level.rooms.get(ridx).map(|r| r.rect);
        if let Some(rect) = room.filter(|_| o_ridx != Some(ridx)) {
            // the walls are as far from the middle as the room's own edges
            let (x, y) = ((rect.x1 + rect.x2) / 2, (rect.y1 + rect.y2) / 2);
            let def = self.mdat(oracle).cloned();
            let cc = def.and_then(|d| self.enexto(Coord::new_unchecked(x, y), &d));
            if let Some(cc) = cc {
                self.rloc_to(oracle, cc, events);
                o_ridx = room_of(self);
            }
        }
        if o_ridx == Some(ridx) {
            if let Some(room) = self.level.room_mut(ridx) {
                room.rtype = DELPHI;
            }
        }
        true
    }

    /// C `remove_mon_from_bones(mtmp)`: the monsters that are one of a kind go.
    // C: bones.c remove_mon_from_bones
    fn remove_mon_from_bones(&mut self, mon: ActorId, events: &mut Vec<GameEvent>) {
        let Some(def) = self.mdat(mon).cloned() else {
            return;
        };
        let m = &self.arena.actors[mon].mon;
        let vlad = Some(M::VLAD_THE_IMPALER);
        let cham = m
            .cham
            .as_ref()
            .and_then(|c| self.ruleset.monster_for_species(c));
        let goes = m.iswiz
            || def.id == Some(M::MEDUSA)
            || matches!(def.msound, MonsterSound::Nemesis | MonsterSound::Leader)
            || def.id == vlad
            || cham.is_some_and(|d| d.id == vlad)
            || (def.id == Some(M::ORACLE) && !self.fixuporacle(mon, events));
        if goes {
            self.mongone(mon, events);
        }
    }

    /// C `give_u_to_m_resistances(mtmp)`: what she could stand by nature, her risen body can.
    // C: mondata.c give_u_to_m_resistances
    fn give_u_to_m_resistances(&mut self, mon: ActorId) {
        let resists = Prop::ALL.into_iter();
        for prop in resists.take_while(|p| *p as u8 <= Prop::StoneRes as u8) {
            if self.uprop(prop).intrinsic & INTRINSIC != 0 {
                self.arena.actors[mon].mon.mintrinsics.0 |= res_to_mr(prop);
            }
        }
    }

    /// C `newebones(mtmp)`: an empty record of the hero it was.
    // C: bones.c newebones
    pub(crate) fn newebones(&mut self, mon: ActorId) {
        let m = &mut self.arena.actors[mon].mon;
        let parentmid = m.m_id;
        m.ebones.get_or_insert_with(|| EBones {
            parentmid,
            ..EBones::default()
        });
    }

    /// The ghost or the risen body is the hero she was.
    // C: part of `savebones` (bones.c)
    fn is_the_dead_hero(&mut self, mon: ActorId) {
        let (ulevel, uhpmax) = (self.hero_level(), self.uhp().1);
        let female = self.flags_female();
        let actor = &mut self.arena.actors[mon];
        actor.level = ulevel.max(1);
        (actor.hp, actor.max_hp) = (uhpmax as u32, uhpmax as u32);
        actor.sex = Some(if female {
            ActorSex::Female
        } else {
            ActorSex::Male
        });
        actor.mon.msleeping = true;
        self.newebones(mon);
        let was = EBones {
            parentmid: self.arena.actors[mon].mon.m_id,
            role: self.role_id.map_or(0, |r| r as u8),
            race: self.hero_race as u8,
            oldalign: crate::peace::alignment_type(self.hero_alignment()) as i8,
            deathlevel: ulevel as u8,
            luck: self.player_luck as i8, // moreluck not included
            mnum: self.role_monster().map_or(-1, |m| m as i16),
            female,
            demigod: self.plight.uevent.udemigod,
            crowned: self.plight.uevent.uhand_of_elbereth != 0,
        };
        self.arena.actors[mon].mon.ebones = Some(was);
    }

    /// C `forget_engravings()`: the next hero has read none.
    // C: engrave.c forget_engravings
    fn forget_engravings(&mut self) {
        for ep in self.level.engravings.values_mut() {
            (ep.erevealed, ep.eread) = (false, false);
        }
    }

    /// A monster for the bones on the hero's own square.
    // C: part of `savebones` (bones.c)
    fn makemon_on_hero(
        &mut self,
        species: M,
        flags: MmFlags,
        events: &mut Vec<GameEvent>,
    ) -> Option<ActorId> {
        let mndx = self.species_index(species);
        let was = std::mem::replace(&mut self.in_mklev, true); // use <u.ux,u.uy> as-is
        let mon = mndx.and_then(|m| self.makemon(Some(m), Some(self.hero_coord()), flags, events));
        self.in_mklev = was;
        if let Some(mon) = mon {
            self.christen_monst(mon, &self.plname());
        }
        mon
    }

    /// The object belongs with the monster: her corpse with her ghost.
    // C: mkobj.c obj_attach_mid
    fn obj_attach_mid(&mut self, obj: ItemId, mon: ActorId) {
        self.arena.items[obj].obj.omid = Some(self.arena.actors[mon].mon.m_id);
    }

    /// Her things go to what she rises as, into her statue, or to the floor under her
    /// ghost; false when no level is kept then.
    // C: part of `savebones` (bones.c)
    fn leaves_her_things(&mut self, corpse: Option<ItemId>, ev: &mut Vec<GameEvent>) -> bool {
        let at = self.hero_coord();
        let arise = self.ending.ugrave_arise;
        let mon = if arise.0 >= 0 {
            // give your possessions to the monster you become
            let species = M(arise.0 as u16);
            let Some(mon) = self.makemon_on_hero(species, MmFlags::NO_MINVENT, ev) else {
                // arise-type might have been genocided
                self.drop_upon_death(None, None, at);
                self.ending.ugrave_arise = GraveArise::NON_PM;
                return false;
            };
            self.give_u_to_m_resistances(mon);
            self.drop_upon_death(Some(mon), None, at);
            let mummy = self.mdat(mon).is_some_and(|d| d.glyph == 'M');
            if mummy && self.m_carrying(mon, K::MUMMY_WRAPPING).is_none() {
                self.mongets(mon, K::MUMMY_WRAPPING, ev);
            }
            self.m_dowear(mon, true, ev);
            Some(mon)
        } else if arise == GraveArise::LEAVESTATUE {
            // embed your possessions in your statue
            let (form, name) = (Some(self.hero.umonnum), self.plname());
            let statue = self.mk_named_object(K::STATUE, form, Some(at), Some(&name));
            self.drop_upon_death(None, Some(statue), at);
            None
        } else {
            self.drop_upon_death(None, None, at);
            let Some(ghost) = self.makemon_on_hero(M::GHOST, MmFlags::NONAME, ev) else {
                return false;
            };
            if let Some(corpse) = corpse.filter(|c| self.arena.items.contains_key(*c)) {
                self.obj_attach_mid(corpse, ghost);
            }
            Some(ghost)
        };
        if let Some(mon) = mon {
            self.is_the_dead_hero(mon);
        }
        true
    }

    /// The monsters, traps and objects of the level know nothing of this hero any more.
    // C: part of `savebones` (bones.c)
    fn level_forgets_hero(&mut self) {
        for mon in self.fmon() {
            let pack = self.minvent(mon);
            self.set_ghostly_objlist(&pack);
            self.resetobjs_saving(&pack);
            let m = &mut self.arena.actors[mon];
            m.mon.mlstmv = 0;
            if m.is_tame || m.tameness > 0 {
                (m.is_tame, m.tameness, m.is_peaceful) = (false, 0, false);
            }
            // observations about the current hero won't apply to future game
            m.mon.seen_resistance = M_SEEN_NOTHING;
        }
        for trap in self.level.traps.values_mut() {
            trap.madeby_u = false;
            trap.tseen = unhideable_trap(trap.trap_type);
        }
        let floor: Vec<ItemId> = self.fobj().into_iter().map(|(id, _)| id).collect();
        let buried: Vec<ItemId> = (self.buriedobjlist().into_iter())
            .map(|(id, _)| id)
            .collect();
        for chain in [floor, buried] {
            self.set_ghostly_objlist(&chain);
            self.resetobjs_saving(&chain);
        }
    }

    /// All memory of the map is cleared.
    // C: part of `savebones` (bones.c)
    fn forget_the_map(&mut self) {
        let level = &mut self.level;
        for sq in level.sq.values_mut() {
            sq.seenv = 0;
            sq.waslit = false;
        }
        level.memory.clear();
        level.posed.clear();
        level.shown.clear();
        level.imagined_objects.clear();
        level.last_seen.clear();
        level.remembered_unseen.clear();
    }

    /// Who died here, how and when, before those the level had already.
    // C: part of `savebones` (bones.c)
    fn bury_in_cemetery(&mut self, how: EndHow, when: Option<i64>, at: Coord) {
        let align = match self.hero_alignment() {
            Alignment::Lawful => "lawful",
            Alignment::Neutral => "neutral",
            Alignment::Chaotic => "chaotic",
            _ => "unaligned", // C: aligns[] has none for A_NONE
        };
        let gender = if self.flags_female() {
            "female"
        } else {
            "male"
        };
        let race = race_stats(self.hero_race).noun;
        let codes = [self.role_name(), race, gender, align].map(filecode);
        let killer = self.ending.game.as_ref().map(|end| end.killer.clone());
        let how = self.formatkiller(&killer.unwrap_or_default(), how, HOW_SIZ, Locale::En);
        let newbones = Cemetery {
            who: format!("{}-{}", self.plname(), codes.join("-")),
            how,
            when: yyyymmddhhmmss(when.unwrap_or_default()),
            frpx: at.x as u8,
            frpy: at.y as u8,
            bonesknown: false,
        };
        self.level.bonesinfo.insert(0, newbones);
    }

    /// C `savebones(how, when, corpse)`: the level with what is left of her, for a later
    /// game; the caller has asked `can_make_bones`.
    // decided: bones in the debug mode: it makes none, so its question about the file that
    // lies there is not asked, and no level is marked as its own
    // C: bones.c savebones
    pub(crate) fn savebones(
        &mut self,
        how: EndHow,
        when: Option<i64>,
        corpse: Option<ItemId>,
        events: &mut Vec<GameEvent>,
    ) {
        self.clear_bypasses(events);
        let bonesid = self.bonesid(self.u_uz());
        if self.bones_file(&bonesid).is_some() {
            return;
        }
        // the game is over: C's lines of what follows are about no one
        let quiet = &mut Vec::new();
        self.unleash_all();
        if self.worn().uball.is_some() {
            self.unpunish(quiet);
        }
        // in case dismounting kills the steed, do so before cleaning up dead monsters
        if self.usteed().is_some() {
            self.dismount_steed(Dismount::Bones, quiet);
        }
        for mon in self.fmon() {
            if !self.deadmonster(mon) {
                self.remove_mon_from_bones(mon, quiet);
            }
        }
        self.dmonsfree();
        self.forget_engravings();
        // the named fruits do not exist, until one of them is found (`goodfruit`)
        for f in &mut self.progress.history.fruits.list {
            f.fid = -f.fid;
        }
        self.purse_to_pack();
        self.set_ghostly_objlist(&self.invent());
        if !self.leaves_her_things(corpse, quiet) {
            return;
        }
        self.level_forgets_hero();
        // the hero is no longer on the map
        let at = self.hero_coord();
        (self.plight.ux0, self.plight.uy0) = (at.x as i16, at.y as i16);
        self.forget_the_map();
        self.bury_in_cemetery(how, when, at);
        self.update_mlstmv();
        let body = self.bones_body();
        self.keep_bones(&bonesid, &body, events);
    }

    /// The level and what stays with it, as a bones file holds them: without the hero and
    /// what she carries, the ways within the dungeon told from this level.
    // C: save.c savelev, savefruitchn, savetrapchn, save_stairs, save_adjust_levelflags
    pub(crate) fn bones_body(&self) -> BonesBody {
        let monsters = self
            .arena
            .actors
            .iter()
            .filter(|(id, _)| *id != self.player_id);
        let stays = |mut id: ItemId| loop {
            match self.arena.items.get(id).map(|it| &it.location) {
                Some(ItemLocation::InContainer(outer)) => id = *outer,
                Some(ItemLocation::CarriedBy(a)) => return *a != self.player_id,
                Some(ItemLocation::Floor(_) | ItemLocation::Buried(_)) => return true,
                _ => return self.level.billobjs.contains(&id),
            }
        };
        let items = self.arena.items.iter().filter(|(id, _)| stays(*id));
        let mut level = self.level.clone();
        // a stored level's stasis stands still
        level.flags.stasis_until -= self.scheduler.turn as i64;
        let uz = self.u_uz();
        super::shift_ways(&mut level, uz.dnum, -uz.dlevel);
        let mut fruits = self.progress.history.fruits.clone();
        fruits.list.retain(|f| f.fid >= 0);
        let timer_stays = |t: &ObjectTimerTarget| match t {
            ObjectTimerTarget::Active(id) => stays(*id),
            ObjectTimerTarget::Spot(_) => true,
            _ => false, // of another level
        };
        let timers = self.object_timers.entries().iter();
        BonesBody {
            fruits,
            level: StoredLevel {
                level,
                monsters: monsters
                    .map(|(id, a)| (id, a.clone()))
                    .map(forgets_temple)
                    .collect(),
                items: items.map(|(id, it)| (id, it.clone())).collect(),
                tmstamp: self.scheduler.turn,
            },
            worms: self.worms.clone(),
            timers: timers.filter(|t| timer_stays(&t.target)).cloned().collect(),
        }
    }
}

/// A priest's shrine is entered anew.
// C: save.c savemonchn
fn forgets_temple((id, mut priest): (ActorId, ActorRecord)) -> (ActorId, ActorRecord) {
    crate::priest::forget_temple_times(&mut priest);
    (id, priest)
}
