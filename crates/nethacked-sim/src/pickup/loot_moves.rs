//! What the hero does with an open container (C pickup.c `use_container` from
//! its question on, `in_or_out_menu`, `menu_loot`; end.c `container_contents`).

use nethacked_arena::ItemId;
use nethacked_core::Reply;
use nethacked_i18n::{objnam, LootRow, LootWhat, Messages};

use super::loot::Looted;
use super::stash::Stashed;
use super::Pickup;
use crate::events::GameEvent;
use crate::question::{
    LiftQuestion, LootQuestion, LootRun, LootStage, LootStep, PendingQuestion, QuestionRow,
    SellQuestion, StashRest,
};
use crate::shk::{SELL_DELIBERATE, SELL_DONTSELL, SELL_NORMAL};
use crate::world::{say, SimulationWorld};

/// A pick to put in: an object, or none for the hero's gold, and how many (0: all).
type Pick = (Option<ItemId>, u32);

/// The letters of the choices of a container's menu that `lootabc` changes, and those it shows.
const LOOTCHARS: &str = "oibrs";
const ABC_CHARS: &[u8; 5] = b"abcde";

impl SimulationWorld {
    /// What the hero can put into `container`: her gold, then the rest of the
    /// pack, in its order.
    // C: pickup.c use_container (inokay), menu_loot
    fn stashable(&self, container: ItemId) -> Vec<Option<ItemId>> {
        let gold = (self.player_gold > 0).then_some(None);
        let pack = self.invent().into_iter().map(Some);
        let all: Vec<_> = gold.into_iter().chain(pack).collect();
        match all.as_slice() {
            [Some(only)] if *only == container => Vec::new(),
            _ => all,
        }
    }

    /// Asks what to do with the container; with nothing to take out or put in
    /// C goes on as for both.
    // C: pickup.c use_container, in_or_out_menu
    pub(super) fn ask_loot(&mut self, mut run: LootRun, events: &mut Vec<GameEvent>) -> Looted {
        let (obj, loc) = (run.container, self.locale);
        let inokay = !self.stashable(obj).is_empty();
        let outmaybe = self.has_contents(obj) || !self.arena.items[obj].obj.cknown;
        if !inokay && !outmaybe {
            run.steps = vec![LootStep::Out, LootStep::In];
            return self.loot_steps(run, events);
        }
        let name = match outmaybe {
            true => self.yname_observe(obj),
            false => self.yname2_observe(obj),
        };
        let (both, reversed) = (
            LootRow::Both { other: inokay },
            LootRow::Reversed { other: outmaybe },
        );
        let choices = [
            (true, ':', LootRow::Look),
            (outmaybe, 'o', LootRow::Out),
            (inokay, 'i', LootRow::In),
            (outmaybe, 'b', both),
            (inokay, 'r', reversed),
            (inokay, 's', LootRow::Stash),
            (!run.more.is_empty(), 'n', LootRow::Next),
            (true, 'q', LootRow::Quit { used: run.used }),
        ];
        let the_box = self.thesimpleoname(obj);
        let rows = (choices.into_iter().filter(|c| c.0)).map(|(_, letter, row)| QuestionRow {
            item: obj,
            letter: self.shown_loot_letter(letter),
            text: Messages::loot_row(row, &the_box, loc),
        });
        self.pending = Some(PendingQuestion::Loot(LootQuestion {
            rows: rows.collect(),
            prompt: Messages::do_what_with(&name, !outmaybe, loc),
            stage: LootStage::Do(run),
        }));
        Looted::Asked
    }

    /// The answer to [`PendingQuestion::Loot`].
    // C: pickup.c doloot_core, use_container
    pub(crate) fn answer_loot(&mut self, reply: Reply) -> Vec<GameEvent> {
        let mut events = Vec::new();
        let Some(PendingQuestion::Loot(q)) = self.pending.take() else {
            return events;
        };
        let auto = matches!(reply, Reply::Auto(_));
        let reply = match reply {
            Reply::Auto(rows) => Reply::Picks(rows.into_iter().map(|row| (row, 0)).collect()),
            reply => reply,
        };
        let picks = match reply {
            Reply::Picks(picks) if picks.iter().all(|(row, _)| *row < q.rows.len()) => Some(picks),
            Reply::Quit => None,
            _ => {
                // the menu takes no other answer
                say(&mut events, &q.prompt);
                self.pending = Some(PendingQuestion::Loot(q));
                return events;
            }
        };
        match q.stage {
            LootStage::Which(conts) => {
                let nothing = picks.as_ref().is_some_and(Vec::is_empty);
                if nothing {
                    self.loot_beside(&mut events);
                    return events;
                }
                let mut picks = picks.unwrap_or_default();
                picks.dedup_by_key(|(row, _)| *row);
                let conts = picks.into_iter().map(|(row, _)| conts[row]).collect();
                self.loot_next(conts, true, false, &mut events);
            }
            LootStage::Do(run) => {
                let key = match picks.as_deref() {
                    Some([(row, _), ..]) => self.loot_letter_meant(q.rows[*row].letter),
                    Some([]) if !run.more.is_empty() => 'n',
                    _ => 'q',
                };
                self.loot_chosen(run, key, &mut events);
            }
            LootStage::Step(mut run) => {
                run.auto = auto;
                let alone = auto && picks.as_ref().is_some_and(Vec::is_empty);
                if alone {
                    say(&mut events, Messages::no_relevant_items(self.locale));
                }
                self.loot_step(run, picks.filter(|_| !alone), &mut events);
            }
        }
        events
    }

    /// The letter the menu shows for the choice `c` (C `lootchars`, `abc_chars`).
    // C: part of `in_or_out_menu` (pickup.c)
    fn shown_loot_letter(&self, c: char) -> char {
        match LOOTCHARS.find(c) {
            Some(at) if self.options.lootabc => char::from(ABC_CHARS[at]),
            _ => c,
        }
    }

    /// The choice that the letter `shown` in the menu stands for.
    // C: part of `in_or_out_menu` (pickup.c)
    fn loot_letter_meant(&self, shown: char) -> char {
        let abc = ABC_CHARS.iter().position(|c| char::from(*c) == shown);
        match abc.filter(|_| self.options.lootabc) {
            Some(at) => char::from(LOOTCHARS.as_bytes()[at]),
            None => shown,
        }
    }

    /// `use_container` with the choice `c` of its menu.
    // C: pickup.c use_container
    fn loot_chosen(&mut self, mut run: LootRun, c: char, events: &mut Vec<GameEvent>) {
        run.steps = match c {
            ':' => {
                run.used |= !self.arena.items[run.container].obj.cknown; // gaining info
                self.container_contents(run.container, events);
                let _ = self.ask_loot(run, events);
                return;
            }
            'o' => vec![LootStep::Out],
            'i' => vec![LootStep::In],
            'b' => vec![LootStep::Out, LootStep::In],
            'r' => vec![LootStep::In, LootStep::Out],
            's' => vec![LootStep::Stash],
            'n' => Vec::new(),
            _ => {
                run.more.clear(); // C ga.abort_looting
                Vec::new()
            }
        };
        self.loot_on(run, events);
    }

    /// Goes on with this container, then with those after it.
    fn loot_on(&mut self, run: LootRun, events: &mut Vec<GameEvent>) {
        let (more, before) = (run.more.clone(), run.took);
        match self.loot_steps(run, events) {
            Looted::Asked => {}
            Looted::Next(took) => self.loot_next(more, false, before || took, events),
            Looted::Abort(took) => self.loot_next(Vec::new(), false, before || took, events),
        }
    }

    /// `use_container` after its question, up to the next one.
    // C: pickup.c use_container
    fn loot_steps(&mut self, mut run: LootRun, events: &mut Vec<GameEvent>) -> Looted {
        let (obj, loc) = (run.container, self.locale);
        while let Some(&step) = run.steps.first() {
            if !self.arena.items.contains_key(obj) || self.ending.game.is_some() {
                break;
            }
            let pack = self.stashable(obj);
            if step == LootStep::Out && !self.has_contents(obj) {
                let who = self.ysimple_name2(obj);
                say(events, &Messages::container_empty(&who, run.changed, loc));
                run.used |= !self.arena.items[obj].obj.cknown;
                self.arena.items[obj].obj.cknown = true;
            } else if step != LootStep::Out && pack.is_empty() {
                let (other, stash) = (!self.pack_is_empty(), step == LootStep::Stash);
                say(events, &Messages::nothing_to_put_in(other, stash, loc));
            } else {
                self.ask_step(run, step, pack);
                return Looted::Asked;
            }
            run.steps.remove(0);
        }
        self.container_done(run)
    }

    /// `menu_loot`'s menu, or the letters `getobj` takes for one thing.
    // C: pickup.c menu_loot
    fn ask_step(&mut self, run: LootRun, step: LootStep, pack: Vec<Option<ItemId>>) {
        let put_in = step != LootStep::Out;
        let list = match put_in {
            true => pack,
            false => (self.arena.items_in_container(run.container).into_iter())
                .map(Some)
                .collect(),
        };
        let letters = (b'a'..=b'z').chain(b'A'..=b'Z').cycle().map(char::from);
        let first = list.iter().flatten().next();
        let chain = first.map_or(Vec::new(), |id| self.nobj_chain(*id));
        let row = |w: &mut Self, item: Option<ItemId>, letter| QuestionRow {
            letter: match item {
                None => '$',
                Some(o) if put_in => w.inv_letter(o),
                Some(_) => letter,
            },
            text: match item {
                None => w.purse_name_observe().unwrap_or_default(),
                Some(o) => w.doname_observe(o),
            },
            item: item.unwrap_or_default(),
        };
        let rows = self.telling_sexes(&chain, |w| {
            let list = list.into_iter().zip(letters);
            list.map(|(item, letter)| row(w, item, letter)).collect()
        });
        let what = if put_in { LootWhat::In } else { LootWhat::Out };
        self.pending = Some(PendingQuestion::Loot(LootQuestion {
            rows,
            prompt: self.loot_what(run.container, what),
            stage: LootStage::Step(run),
        }));
    }

    /// What is asked of the things that go into `container`, or come out.
    // C: part of pickup.c menu_loot, invent.c getobj
    pub fn loot_what(&mut self, container: ItemId, what: LootWhat) -> String {
        let [ask, last_r] = Messages::loot_what(what, self.locale);
        let (name, alt) = (&objnam::doname, Some(&objnam::ansimpleoname as _));
        // C sets cknown before it asks for the things, not for their kinds;
        // here the answer sets it, and the name already tells it
        let cknown = self.arena.items[container].obj.cknown;
        self.arena.items[container].obj.cknown |= what == LootWhat::Out;
        let asked = self.safe_qbuf_observe(ask, "?", container, name, alt, last_r);
        self.arena.items[container].obj.cknown = cknown;
        asked
    }

    /// The picks of a step; `None`: she named no kind of objects.
    // C: pickup.c menu_loot
    fn loot_step(
        &mut self,
        mut run: LootRun,
        picks: Option<Vec<(usize, u32)>>,
        events: &mut Vec<GameEvent>,
    ) {
        let step = run.steps.remove(0);
        let mut picks = picks.map(|mut p| {
            let mut seen = Vec::new();
            p.retain(|(row, _)| {
                !seen.contains(row) && {
                    seen.push(*row);
                    true
                }
            });
            p
        });
        if step == LootStep::Out {
            let Some(picks) = picks else {
                return self.loot_on(run, events);
            };
            self.arena.items[run.container].obj.cknown = true;
            run.used |= !picks.is_empty() && !run.auto; // n_looted
            let inside = self.arena.items_in_container(run.container);
            let quan = |o: ItemId| self.arena.items[o].quantity;
            let count = |o, n: u32| if n == 0 { quan(o) } else { n.min(quan(o)) };
            let picks = picks.into_iter().map(|(row, n)| (inside[row], n));
            let picks = picks.map(|(o, n)| (o, count(o, n))).collect();
            self.pickup_encumbrance = 0;
            return self.loot_out(run, picks, events);
        }
        if step == LootStep::Stash {
            picks.iter_mut().for_each(|p| p.truncate(1));
        }
        let picks = picks.unwrap_or_default();
        run.used |= !picks.is_empty() && step == LootStep::In && !run.auto; // n_looted
        let pack = self.stashable(run.container);
        let picks = picks.into_iter().map(|(row, n)| (pack[row], n)).collect();
        if self.shops_container(run.container) {
            // don't sell when putting the item into your own container, but
            // handle billing correctly
            let hers = self.arena.items[run.container].obj.no_charge;
            self.sellobj_state(if hers { SELL_DONTSELL } else { SELL_DELIBERATE });
        }
        self.loot_in(run, picks, events);
    }

    /// `out_container` of each of `picks`, then what comes next.
    // C: pickup.c menu_loot, out_container
    pub(crate) fn loot_out(
        &mut self,
        mut run: LootRun,
        picks: Vec<(ItemId, u32)>,
        events: &mut Vec<GameEvent>,
    ) {
        let mut picks = picks.into_iter();
        while let Some((obj, count)) = picks.next() {
            if !self.touch_artifact(obj, events) {
                continue;
            }
            if self.fatal_corpse_mistake(obj, false, events) {
                break;
            }
            let lift = self.lift_object(obj, Some(run.container), count, false, events);
            match self.lift(obj, lift, events) {
                Pickup::Nothing => {}
                Pickup::Taken => run.used = true,
                Pickup::Stop => break,
                Pickup::Asked => {
                    if let Some(PendingQuestion::Lift(LiftQuestion { rest, loot, .. })) =
                        &mut self.pending
                    {
                        (*rest, *loot) = (picks.collect(), Some(run));
                    }
                    return;
                }
            }
        }
        self.loot_on(run, events);
    }

    /// `in_container` of each of `picks`, then what comes next.
    // C: pickup.c menu_loot, use_container
    fn loot_in(&mut self, mut run: LootRun, picks: Vec<Pick>, events: &mut Vec<GameEvent>) {
        let mut picks = picks.into_iter();
        while let Some((item, count)) = picks.next() {
            let whole = item.map_or(0, |o| self.arena.items[o].quantity);
            let part = item.is_some() && count > 0 && count < whole;
            let obj = match item {
                None => self.getobj_gold((count > 0).then_some(count)),
                Some(o) if part => Some(self.splitobj(o, count)),
                Some(o) => Some(o),
            };
            let Some(obj) = obj else { continue };
            let was_unpaid = self.arena.items[obj].obj.unpaid;
            let stashed = self.in_container(obj, run.container, events);
            if stashed == Stashed::Asked {
                if let Some(PendingQuestion::Sell(SellQuestion { stash, .. })) = &mut self.pending {
                    *stash = Some(StashRest {
                        run,
                        was_unpaid,
                        rest: picks.collect(),
                    });
                }
                return;
            }
            match (stashed, item.filter(|_| part)) {
                (Stashed::Stop, _) => {
                    run.used |= !run.auto; // `A` counts what went in
                    break;
                }
                (Stashed::Kept, Some(parent)) => {
                    let _ = self.unsplitobj(obj, parent, events);
                }
                (Stashed::Kept, None) => {}
                _ => run.used = true,
            }
        }
        self.loot_on(run, events);
    }

    /// `in_container` after the shopkeeper's offer for `obj`, and the rest.
    // C: pickup.c in_container, menu_loot
    pub(crate) fn stash_sold(&mut self, obj: ItemId, rest: StashRest, events: &mut Vec<GameEvent>) {
        let StashRest {
            mut run,
            was_unpaid,
            rest,
        } = rest;
        let stashed = self.stow(obj, run.container, was_unpaid, events);
        run.used |= !run.auto || stashed != Stashed::Stop;
        match stashed {
            Stashed::Stop => self.loot_on(run, events),
            _ => self.loot_in(run, rest, events),
        }
    }

    /// `use_container`'s "containerdone:".
    // C: pickup.c use_container
    fn container_done(&mut self, run: LootRun) -> Looted {
        self.sellobj_state(SELL_NORMAL);
        let Some(item) = self.arena.items.get_mut(run.container) else {
            return Looted::Abort(run.used); // it blew up
        };
        item.obj.cknown |= run.used;
        Looted::Next(run.used)
    }
}
