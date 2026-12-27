//! A bones level found by a later hero: C bones.c `getbones` and what a level that holds a
//! dead hero does differently.

use nethacked_arena::{ItemId, ItemLocation};
use nethacked_data::ItemKindId as K;
use nethacked_i18n::Messages;
use nethacked_types::BUFSZ;

use super::BonesBody;
use crate::end::{EndHow, Killer};
use crate::events::GameEvent;
use crate::fruit::sanitize_name;
use crate::world::{say, SimulationWorld};

impl SimulationWorld {
    /// C `getbones()`: once in three times the level is the one a dead hero left, if the host
    /// keeps one. False: the level is to be made.
    // decided: bones in the debug mode: it reads none, so its questions are not asked and no
    // level is announced; the draw stays
    // C: bones.c getbones
    pub(crate) fn getbones(&mut self, events: &mut Vec<GameEvent>) -> bool {
        // save bones files for real games
        if self.discover() || !self.options.bones {
            return false;
        }
        // only once in three times do we find bones
        if self.rn2(3) != 0 || self.wizard() || self.no_bones_level(self.u_uz()) {
            return false;
        }
        let bonesid = self.bonesid(self.u_uz());
        if self.bones_file(&bonesid).is_none() {
            return false;
        }
        let ok = match self.open_bones(&bonesid, events) {
            Ok(Some(body)) => {
                self.level_of_the_dead(body, events);
                true
            }
            Ok(None) => false, // unusable
            Err(oldbonesid) => {
                self.trickery(&oldbonesid, &bonesid, events);
                return self.ending.game.is_some();
            }
        };
        self.sanitize_engravings();
        self.progress.history.roleplay.numbones += 1;
        self.take_bones(&bonesid, events);
        ok
    }

    /// The level is read; those of its monsters that this game cannot have go, and its
    /// objects are this game's.
    // C: part of `getbones` (bones.c)
    fn level_of_the_dead(&mut self, body: BonesBody, events: &mut Vec<GameEvent>) {
        for (mon, defunct) in self.getlev_ghostly(body, events) {
            let name = &mut self.arena.actors[mon].mon.mgivenname;
            *name = name.as_deref().map(sanitize_name);
            if defunct {
                self.mongone(mon, events);
            } else {
                // to correctly reset named artifacts on the level
                self.resetobjs_restoring(&self.minvent(mon));
            }
        }
        let floor = self.fobj().into_iter().map(|(id, _)| id);
        self.resetobjs_restoring(&floor.collect::<Vec<ItemId>>());
        let buried = self.buriedobjlist().into_iter().map(|(id, _)| id);
        self.resetobjs_restoring(&buried.collect::<Vec<ItemId>>());
        self.fix_shop_damage(events);
    }

    /// C `trickery(reason)`: the file is of another level. The game is over.
    // C: restore.c trickery; bones.c getbones
    fn trickery(&mut self, old: &str, asked: &str, events: &mut Vec<GameEvent>) {
        for line in Messages::trickery(self.locale) {
            say(events, line);
        }
        let reason = Messages::other_bones_level(old, asked, self.locale);
        events.extend(self.end_game(EndHow::Tricked, Killer::bare(reason)));
    }

    /// C `sanitize_engravings()`: no control character of another's text is shown.
    // C: engrave.c sanitize_engravings
    fn sanitize_engravings(&mut self) {
        for ep in self.level.engravings.values_mut() {
            ep.text = sanitize_name(&ep.text);
        }
    }

    /// C `bones_include_name(name)`: a hero of this name lies here.
    // C: bones.c bones_include_name
    pub(crate) fn bones_include_name(&self, name: &str) -> bool {
        // the hyphen avoids partial matches
        let who = format!("{name}-");
        let mut dead = self.level.bonesinfo.iter();
        dead.any(|bp| bp.who.starts_with(&who))
    }

    /// C `familiar_level_msg()`: she has died here before.
    // C: do.c familiar_level_msg
    pub(crate) fn familiar_level_msg(&mut self, events: &mut Vec<GameEvent>) {
        let which = self.rn2(4);
        let (dreams, blind) = (self.hallucination(), self.blind());
        if let Some(line) = Messages::familiar_level(which, dreams, blind, self.locale) {
            say(events, &line);
        }
    }

    /// C `fix_ghostly_obj(obj)`: a dead hero's bow is fitted to the hand of this one.
    // C: bones.c fix_ghostly_obj
    pub(crate) fn fix_ghostly_obj(&mut self, obj: ItemId, events: &mut Vec<GameEvent>) {
        if !self.arena.items[obj].obj.ghostly {
            return;
        }
        // asymmetrical weapons
        let bows = [K::BOW, K::ELVEN_BOW, K::ORCISH_BOW, K::YUMI, K::BOOMERANG];
        if self.otyp(obj).is_some_and(|k| bows.contains(&k)) {
            let name = self.the_xname_observe(obj);
            let hand = self.hero.uhandedness;
            say(events, &Messages::adjusts_to_hand(&name, hand, self.locale));
        }
        self.arena.items[obj].obj.ghostly = false;
    }

    /// Whether the file's level is one that a game can hold: its map has C's size, its worms
    /// have their numbers, its texts stand on a line, and no container is in itself.
    pub(super) fn is_whole(body: &BonesBody) -> bool {
        let level = &body.level;
        let columns = &level.level.tiles;
        if columns.len() != nethacked_types::COLNO
            || columns.iter().any(|c| c.len() != nethacked_types::ROWNO)
            || body.worms.segments.len() != crate::worm::Worms::default().segments.len()
            || body.worms.growtime.len() != body.worms.segments.len()
        {
            return false;
        }
        // C counts the blanks of a text again, so its file has no such number to trust
        if level.level.engravings.values().any(|ep| ep.off >= BUFSZ) {
            return false;
        }
        let worms = body.worms.segments.len();
        if (level.monsters.iter()).any(|(_, m)| usize::from(m.mon.wormno) >= worms) {
            return false;
        }
        let place: std::collections::HashMap<_, _> =
            (level.items.iter().map(|(id, it)| (*id, &it.location))).collect();
        level.items.iter().all(|(id, _)| {
            let mut at = *id;
            for _ in 0..=level.items.len() {
                match place.get(&at) {
                    Some(ItemLocation::InContainer(outer)) => at = *outer,
                    _ => return true,
                }
            }
            false
        })
    }
}
