//! C `nh.gamestate` (nhlua.c `nhl_gamestate`): what the hero of a new game
//! had is put aside while she is in the tutorial, and comes back when she leaves it.

#[cfg(feature = "oracle")]
use nethacked_arena::ItemId;
use nethacked_data::WornMask;
use nethacked_i18n::Messages;

use super::{HeroAside, PutAside, Vitals};
use crate::events::GameEvent;
use crate::progress::HeroProgress;
use crate::world::{say, SimulationWorld};

/// C `gl.lastinvnr` before the first letter: the next one to try is `a`.
const NO_LETTER_YET: u8 = 51;

impl SimulationWorld {
    /// C `nh.gamestate()` stores the state, `nh.gamestate(true)` brings it back. What is not
    /// stored cannot come back, nor be stored twice.
    // C: nhlua.c nhl_gamestate
    pub(crate) fn nhl_gamestate(&mut self, reststate: bool, events: &mut Vec<GameEvent>) {
        match (reststate, self.progress.tutorial.aside.is_some()) {
            (true, true) => self.game_comes_back(events),
            (false, false) => self.game_put_aside(events),
            // C's impossible(): inconsistent state
            _ => {}
        }
    }

    /// C `gmst_invent`: what the hero of the tutorial had before it.
    #[cfg(feature = "oracle")]
    pub(crate) fn put_aside(&self) -> Vec<ItemId> {
        let aside = self.progress.tutorial.aside.as_ref();
        aside.map_or(Vec::new(), |aside| {
            aside.pack.iter().map(|&(id, _)| id).collect()
        })
    }

    // C: nhlua.c nhl_gamestate
    fn game_put_aside(&mut self, events: &mut Vec<GameEvent>) {
        let mut pack = Vec::new();
        for obj in self.invent() {
            let wornmask = self.owornmask(obj);
            self.setnotworn_said(obj, events);
            self.freeinv(obj, events);
            pack.push((obj, wornmask.0));
        }
        pack.reverse(); // each went to the head of C's list
        self.lastinvnr = NO_LETTER_YET;
        let gold = (
            std::mem::take(&mut self.player_gold),
            self.ending.gold_oid.take(),
            std::mem::take(&mut self.ending.gold_dknown),
        );
        self.progress.tutorial.aside = Some(Box::new(PutAside {
            moves: self.scheduler.turn,
            pack,
            gold,
            hero: self.hero_aside(),
            discoveries: self.objects.all_disco(),
            vitals: Vitals {
                born: self.births.clone(),
                flags: self.mvflags.clone(),
                died: self.ending.died.clone(),
                photographed: self.progress.photographed.clone(),
            },
            spells: std::mem::take(&mut self.spells.spl_book),
        }));
    }

    /// C `struct u` as it is, but for where she is.
    fn hero_aside(&self) -> HeroAside {
        let mut progress = self.progress.clone();
        progress.tutorial = Default::default();
        HeroAside {
            actor: self.arena.actors[self.player_id].clone(),
            hero: self.hero.clone(),
            props: self.hero_props.clone(),
            conducts: self.conducts.clone(),
            gods: self.gods.clone(),
            plight: self.plight.clone(),
            ball_chain: self.ball_chain.clone(),
            rooms: self.hero_rooms.clone(),
            progress,
            luck: self.player_luck,
            alignment_record: self.alignment_record,
            ublessed: self.divine_protection,
            umovement: self.scheduler.hero_energy,
            pw: self.player_pw,
            max_pw: self.player_max_pw,
            spell_protection: (self.spells.usptime, self.spells.uspmtime),
            umoney0: self.ending.umoney0,
            umortality: self.ending.umortality,
            ugrave_arise: self.ending.ugrave_arise,
        }
    }

    /// C also frees what is aside when the game ends in the tutorial; here it goes with the
    /// world.
    // C: nhlua.c nhl_gamestate, free_tutorial
    fn game_comes_back(&mut self, events: &mut Vec<GameEvent>) {
        let Some(aside) = self.progress.tutorial.aside.take() else {
            return;
        };
        self.scheduler.turn = aside.moves;
        say(events, &Messages::resetting_time(aside.moves, self.locale));
        self.lastinvnr = NO_LETTER_YET;
        for obj in self.invent() {
            self.useupall(obj);
        }
        for &(obj, wornmask) in &aside.pack {
            self.addinv_nomerge(obj, events);
            if wornmask != 0 {
                self.setworn_said(Some(obj), WornMask(wornmask), events);
            }
        }
        let ending = &mut self.ending;
        (self.player_gold, ending.gold_oid, ending.gold_dknown) = aside.gold;
        // as in C, over what the worn things have just given her: she has none of their
        // powers until she puts them on again
        self.hero_comes_back(aside.hero);
        self.objects.set_all_disco(aside.discoveries);
        self.births = aside.vitals.born;
        self.mvflags = aside.vitals.flags;
        self.ending.died = aside.vitals.died;
        self.progress.photographed = aside.vitals.photographed;
        self.init_uhunger(events);
        self.spells.spl_book = aside.spells;
        self.spells.spl_orderindx.clear(); // an order of the other book's spells
    }

    /// `struct u` again, but for where she is.
    fn hero_comes_back(&mut self, u: HeroAside) {
        self.arena.actors[self.player_id] = u.actor;
        self.hero = u.hero;
        self.hero_props = u.props;
        self.conducts = u.conducts;
        self.gods = u.gods;
        self.plight = u.plight;
        self.ball_chain = u.ball_chain;
        self.hero_rooms = u.rooms;
        self.progress.hero_comes_back(u.progress);
        self.player_luck = u.luck;
        self.alignment_record = u.alignment_record;
        self.divine_protection = u.ublessed;
        self.scheduler.hero_energy = u.umovement;
        self.player_pw = u.pw;
        self.player_max_pw = u.max_pw;
        (self.spells.usptime, self.spells.uspmtime) = u.spell_protection;
        self.ending.umoney0 = u.umoney0;
        self.ending.umortality = u.umortality;
        self.ending.ugrave_arise = u.ugrave_arise;
    }
}

impl HeroProgress {
    /// What of `was` is C's `struct u`; the rest are globals that the tutorial changes for good.
    fn hero_comes_back(&mut self, was: HeroProgress) {
        let now = std::mem::replace(self, was);
        self.tutorial = now.tutorial;
        self.last_reported_encumbrance = now.last_reported_encumbrance;
        self.next_attrib_check = now.next_attrib_check;
        self.wailmsg = now.wailmsg;
        self.photographed = now.photographed;
        let was = std::mem::replace(&mut self.history, now.history);
        let history = &mut self.history;
        history.uachieved = was.uachieved;
        history.amulet_wish = was.amulet_wish;
        history.minor_oracle = was.minor_oracle;
        history.major_oracle = was.major_oracle;
        history.read_tribute = was.read_tribute;
        history.roleplay = was.roleplay;
    }
}
