//! The monsters of the debug mode's choice (C read.c `create_particular`), which
//! makemon.c `create_critters` asks for one after another. C waits inside the loop: here what
//! is left of it, and what its caller does after it, waits in the question.

use std::sync::Arc;

use nethacked_arena::{ActorId, ItemId};
use nethacked_core::Reply;
use nethacked_data::mondata::{hides_under, is_female, is_hider, is_male};
use nethacked_data::{pmname, MonGender, MonsterDef, MonsterSpeciesId as M};
use nethacked_i18n::{ChangeLine, DebugLine, Messages};
use serde::{Deserialize, Serialize};

use super::ClassPick;
use crate::engrave::Doengrave;
use crate::events::GameEvent;
use crate::mdeath::NO_NC_FLAGS;
use crate::mkobj::species::Mndx;
use crate::mon_types::MmFlags;
use crate::naming::mungspaces;
use crate::polyself::class::name_to_monclass;
use crate::question::{MagicAsk, PendingQuestion};
use crate::wish::names::name_to_mon;
use crate::wish::text::strstri;
use crate::world::{say, SimulationWorld};

/// C `CP_TRYLIM`.
const CP_TRYLIM: u32 = 5;
/// C `QUAN_LIMIT`: one monster to a square, `ROWNO * (COLNO - 1)`.
const QUAN_LIMIT: u32 = 21 * 79;

/// Who called `create_critters`: what C does once it returns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CrittersFor {
    /// A spell: nothing is left to do.
    Spell,
    /// The debug mode's own command, which makes no monster but the one she names.
    Genesis,
    /// A scroll in the pack (read.c `doread`).
    Scroll(ItemId),
    /// A zapped wand (zap.c `zapnodir`, `dozap`).
    Wand(ItemId),
    /// A wand she engraves with (engrave.c `doengrave`), with the text the command gave.
    Engraving {
        wand: ItemId,
        writing: Box<Doengrave>,
        text: Option<String>,
    },
}

/// What `create_critters` has still to make.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Critters {
    cnt: u32,
    species: Option<Mndx>,
    known: bool,
    pub(crate) caller: CrittersFor,
}

/// C `struct _create_particular_data`.
// C: read.c create_particular_parse
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Particular {
    quan: u32,
    /// The segments of a long worm.
    worm_segs: u32,
    /// A class's letter, where no species was named.
    class: Option<char>,
    /// The species; the hero's role where a class, or anything, will do.
    which: Mndx,
    /// The female, or the male, was asked for.
    female: Option<bool>,
    /// The name is of the other sex than the one asked for.
    contrary: bool,
    random: bool,
    tame: bool,
    peaceful: bool,
    hostile: bool,
    sleeping: bool,
    saddled: bool,
    invisible: bool,
    hidden: bool,
}

/// Blanks the first `word` of `line`; whether it was there.
fn blanked(line: &mut String, word: &str) -> bool {
    let Some(at) = strstri(line.as_bytes(), word) else {
        return false;
    };
    line.replace_range(at..at + word.len(), &" ".repeat(word.len()));
    true
}

/// Takes `word` off the front of `line`; whether it was there.
fn taken(line: &mut String, word: &str) -> bool {
    let there = strstri(line.as_bytes(), word) == Some(0);
    if there {
        line.drain(..word.len());
    }
    there
}

impl SimulationWorld {
    /// C `create_critters(cnt, mptr, FALSE)`: the debug mode's hero is asked for each kind.
    /// `None` while she is; `critters_are_over` then does what `caller` does after it.
    // C: makemon.c create_critters
    pub(crate) fn create_critters_for(
        &mut self,
        (cnt, species): (u32, Option<Mndx>),
        caller: CrittersFor,
        events: &mut Vec<GameEvent>,
    ) -> Option<bool> {
        if !self.wizard() {
            return Some(self.create_critters(cnt, species, events));
        }
        self.ask_particular(
            Critters {
                cnt,
                species,
                known: false,
                caller,
            },
            (CP_TRYLIM, false),
        );
        None
    }

    /// The debug mode's command that makes a monster of the kind she types: it takes no time.
    // C: wizcmds.c wiz_genesis
    #[cfg(feature = "oracle")]
    pub(crate) fn wiz_genesis(&mut self) {
        let critters = Critters {
            cnt: 1,
            species: None,
            known: false,
            caller: CrittersFor::Genesis,
        };
        self.ask_particular(critters, (CP_TRYLIM, false));
    }

    fn ask_particular(&mut self, critters: Critters, (tryct, altmsg): (u32, bool)) {
        let prompt = DebugLine::CreateWhat(tryct < CP_TRYLIM).text(self.locale);
        let ask = MagicAsk::CreateKind {
            critters,
            tryct,
            altmsg,
        };
        self.ask_magic(ask, prompt.into(), Vec::new());
    }

    /// The answer to `create_particular`'s questions.
    // C: read.c create_particular
    pub(crate) fn answer_particular(
        &mut self,
        ask: MagicAsk,
        reply: &Reply,
        events: &mut Vec<GameEvent>,
    ) {
        match ask {
            MagicAsk::CreateKind {
                critters,
                tryct,
                altmsg,
            } => {
                let Reply::Text(line) = reply else {
                    return self.critters_go_on(critters, false, events); // ESC
                };
                let line = mungspaces(line);
                if let Some(wanted) = self.create_particular_parse(&line) {
                    return self.force_or_create(critters, wanted, events);
                }
                // no good; try again...
                let heard = line.is_empty() && !altmsg && tryct >= 2;
                match heard {
                    true => say(events, DebugLine::CreateAgain.text(self.locale)),
                    false => say(
                        events,
                        &Messages::change_line(ChangeLine::NeverHeard, self.locale),
                    ),
                }
                if tryct > 1 {
                    return self.ask_particular(critters, (tryct - 1, altmsg || heard));
                }
                say(events, Messages::enough_tries(self.locale));
                self.critters_go_on(critters, false, events);
            }
            MagicAsk::ForceKind {
                critters,
                mut wanted,
                instead,
            } => {
                let first = wanted.which;
                if *reply != Reply::Yes {
                    wanted.which = instead;
                }
                let made = self.create_particular_creation(&wanted, Some(first), events);
                self.critters_go_on(critters, made, events);
            }
            _ => {}
        }
    }

    // C: read.c create_particular_parse
    fn create_particular_parse(&mut self, line: &str) -> Option<Particular> {
        // C: `gm.multi` is the count before ^G, a key no frontend has
        let initquan = 1;
        let digits = line.bytes().take_while(u8::is_ascii_digit).count();
        let mut line = line.to_string();
        let mut d = Particular {
            quan: initquan,
            which: self.hero.umonster, // an arbitrary index into mons[]
            ..Particular::default()
        };
        // quantity, or long worm segments
        if digits > 0 {
            let number: String = line.drain(..digits).collect();
            d.quan = number.parse().unwrap_or(u32::MAX);
            line = line.trim_start_matches(' ').to_string();
            if line.starts_with('-') {
                line.remove(0);
            }
            if blanked(&mut line, "segment ") {
                d.worm_segs = d.quan;
                d.quan = initquan;
            }
        }
        if !(1..=QUAN_LIMIT).contains(&d.quan) {
            d.quan = QUAN_LIMIT.saturating_sub(self.monster_census(false) as u32);
        }
        d.saddled = blanked(&mut line, "saddled ");
        d.sleeping = blanked(&mut line, "sleeping ");
        d.invisible = blanked(&mut line, "invisible ");
        d.hidden = blanked(&mut line, "hidden ");
        // check "female" before "male" to avoid false hit mid-word
        if blanked(&mut line, "female ") {
            d.female = Some(true);
        }
        if blanked(&mut line, "male ") {
            d.female = Some(false);
        }
        let mut line = mungspaces(&line);
        // the initial disposition
        d.tame = taken(&mut line, "tame ");
        d.peaceful = !d.tame && taken(&mut line, "peaceful ");
        d.hostile = !d.tame && !d.peaceful && taken(&mut line, "hostile ");
        if line == "*" || line == "random" {
            d.random = true;
            return Some(d);
        }
        self.particular_kind(&line, d)
    }

    /// The species, or the class, that `name` tells.
    // C: part of read.c create_particular_parse
    fn particular_kind(&self, name: &str, mut d: Particular) -> Option<Particular> {
        let name = &*self.form_in_english(name);
        let mut named_sex = Some(MonGender::Neutral);
        let which = name_to_mon(name.as_bytes(), &mut named_sex);
        let named_female = match named_sex {
            Some(MonGender::Female) => Some(true),
            Some(MonGender::Male) => Some(false),
            _ => None,
        };
        match d.female {
            Some(asked) => d.contrary = named_female.is_some_and(|named| named != asked),
            None => d.female = named_female,
        }
        let which = which.or_else(|| match name_to_monclass(name) {
            (_, Some(kind)) => Some(kind),
            (Some('I'), None) => Some(M::STALKER), // not an actual monster class
            (class, None) => {
                d.class = class;
                None
            }
        });
        if let Some(kind) = which {
            d.which = usize::from(kind.0);
        }
        (which.is_some() || d.class.is_some()).then_some(d)
    }

    /// "Creating %s instead; force %s?", or the creation at once.
    // C: part of read.c create_particular_creation
    fn force_or_create(
        &mut self,
        critters: Critters,
        mut wanted: Particular,
        events: &mut Vec<GameEvent>,
    ) {
        let first = wanted.which;
        let instead = match wanted.random {
            true => None,
            false => self.cant_revive(first, false, None),
        };
        if let Some(instead) = instead {
            if self.ruleset.monsters[first].id != Some(M::LONG_WORM_TAIL) {
                let name = |m: Mndx| {
                    let id = self.ruleset.monsters[m].id;
                    id.map_or("", |id| pmname(id, MonGender::Neutral))
                };
                let prompt = Messages::force_kind(name(instead), name(first), self.locale);
                let ask = MagicAsk::ForceKind {
                    critters,
                    wanted,
                    instead,
                };
                return self.ask_magic(ask, prompt, Vec::new());
            }
            wanted.which = instead;
        }
        let first = (!wanted.random).then_some(first);
        let made = self.create_particular_creation(&wanted, first, events);
        self.critters_go_on(critters, made, events);
    }

    /// Makes what is wanted; `first` is what she named, whatever `cant_revive` made of it.
    // C: read.c create_particular_creation
    fn create_particular_creation(
        &mut self,
        d: &Particular,
        first: Option<Mndx>,
        events: &mut Vec<GameEvent>,
    ) -> bool {
        let rules = Arc::clone(&self.ruleset);
        let segmented = rules.monsters[d.which].id == Some(M::LONG_WORM) && d.worm_segs > 0;
        let mut made_any = false;
        for _ in 0..d.quan {
            let kind = match d.class {
                Some(class) => self.mkclass(class, ClassPick::default()),
                None if d.random => self.rndmonst(),
                None => Some(d.which),
            };
            let flags = particular_flags(d, kind.map(|m| &rules.monsters[m]), segmented);
            let at = self.hero_coord();
            let Some(mon) = self.makemon(kind, Some(at), flags, events) else {
                // quit trying if creation failed and is going to repeat
                if d.class.is_none() && !d.random {
                    break;
                }
                continue;
            };
            self.make_as_asked(mon, d, segmented, events);
            made_any = true;
            // in case we got a doppelganger instead of what was asked for, make it start out
            // looking like what was asked for
            let cham = self.arena.actors[mon].mon.cham;
            let named = first.map(|m| rules.monsters[m].actor_species());
            if cham.is_some() && named.is_some() && cham != named {
                self.newcham(mon, first, NO_NC_FLAGS, false, events);
            }
        }
        made_any
    }

    /// The tail, the temper, the saddle and the state that were asked for.
    // C: part of read.c create_particular_creation
    fn make_as_asked(
        &mut self,
        mon: ActorId,
        d: &Particular,
        segmented: bool,
        events: &mut Vec<GameEvent>,
    ) {
        let at = self.arena.actors[mon].coord;
        if segmented {
            self.initworm(mon, d.worm_segs);
            self.place_worm_tail_randomly(mon, at);
        }
        if d.tame {
            self.tamedog(mon, None, false, events);
        } else if d.peaceful || d.hostile {
            let m = &mut self.arena.actors[mon];
            (m.tameness, m.is_peaceful) = (0, d.peaceful); // sanity precaution
            self.set_malign(mon);
        }
        if d.saddled {
            self.put_saddle_on_mon(None, mon, events); // which asks whether it can
        }
        let hides = self.mdat(mon).is_some_and(|m| {
            (is_hider(m) && m.glyph != 'm')
                || (hides_under(m) && self.placed_top(at).is_some())
                || (m.glyph == ';' && self.is_pool(at))
        });
        let m = &mut self.arena.actors[mon].mon;
        m.mundetected |= d.hidden && hides;
        m.msleeping |= d.sleeping;
        if (d.hidden || d.invisible) && !self.canspotmon(&self.arena.actors[mon]) {
            self.flash_mon(mon, events);
        }
    }

    /// The loop of `create_critters` after `create_particular`: ESC shuts off prompting.
    // C: makemon.c create_critters
    fn critters_go_on(&mut self, mut run: Critters, made: bool, events: &mut Vec<GameEvent>) {
        if run.caller == CrittersFor::Genesis {
            return;
        }
        if made {
            (run.known, run.cnt) = (true, run.cnt - 1);
            if run.cnt > 0 {
                return self.ask_particular(run, (CP_TRYLIM, false));
            }
        }
        let known = self.create_critters(run.cnt, run.species, events) || run.known;
        self.critters_are_over(run.caller, known, events);
    }

    /// What C does after `create_critters` returns.
    // C: part of read.c doread; part of zap.c zapnodir, dozap; part of engrave.c doengrave
    fn critters_are_over(&mut self, caller: CrittersFor, known: bool, events: &mut Vec<GameEvent>) {
        match caller {
            CrittersFor::Spell | CrittersFor::Genesis => {}
            CrittersFor::Scroll(scroll) => self.reading_ends(scroll, known),
            CrittersFor::Wand(wand) => {
                if known {
                    self.zapnodir_learns(wand);
                }
                self.finalize_wand_lifetime(Some(wand), events);
            }
            CrittersFor::Engraving {
                wand,
                writing,
                text,
            } => {
                if known {
                    self.zapnodir_learns(wand);
                }
                let took = self.engrave_on(*writing, text.as_deref(), events);
                self.command_time(took);
            }
        }
    }

    /// What the wand in hand waits for: which monsters to create.
    pub(crate) fn critters_are_asked(&mut self) -> Option<&mut CrittersFor> {
        match &mut self.pending {
            Some(PendingQuestion::Magic(q)) => match &mut q.ask {
                MagicAsk::CreateKind { critters, .. } => Some(&mut critters.caller),
                _ => None,
            },
            _ => None,
        }
    }
}

// C: part of read.c create_particular_creation
fn particular_flags(d: &Particular, kind: Option<&MonsterDef>, segmented: bool) -> MmFlags {
    let mut flags = MmFlags::NONE;
    let either = kind.is_none_or(|m| !is_male(m) && !is_female(m));
    // an explicit sex overrides a name of the other one
    if d.contrary || either {
        flags = match d.female {
            Some(true) => MmFlags::FEMALE,
            Some(false) => MmFlags::MALE,
            None => MmFlags::NONE,
        };
    }
    if !d.contrary {
        flags = flags | MmFlags::NOEXCLAM; // no surprise
    }
    if d.invisible {
        flags = flags | MmFlags::MINVIS;
    }
    if segmented {
        flags = flags | MmFlags::NOTAIL;
    }
    flags
}
