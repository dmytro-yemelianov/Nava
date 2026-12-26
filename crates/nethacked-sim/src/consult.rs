//! The Oracle's consultations (C rumors.c `doconsult`, `outoracle`). Her
//! offers are questions of `question/pages.rs`; what follows an answer is here.

use nethacked_arena::ActorId;
use nethacked_core::energy::NORMAL_SPEED;
use nethacked_core::Reply;
use nethacked_data::achievements::ACH_ORCL;
use nethacked_data::lore::ORACLES;
use nethacked_i18n::{monnam::monnam_cap, LoreLine};

use crate::attributes::Attr;
use crate::end::more_experienced;
use crate::events::GameEvent;
use crate::history::OracleFile;
use crate::world::{say, SimulationWorld};

/// C `doconsult`'s `minor_cost`, and the base and step of its `major_cost`.
const MINOR_COST: i64 = 50;
const MAJOR_BASE: i64 = 500;
const MAJOR_PER_LEVEL: i64 = 50;

impl SimulationWorld {
    /// C `doconsult(oracl)`: the hero #chats with the Oracle, who refuses or
    /// makes her offer; [`Self::answer_consultation`] goes on.
    // C: rumors.c doconsult
    pub fn doconsult(&mut self, oracle: ActorId, events: &mut Vec<GameEvent>) {
        self.moveloop.multi = 0;
        let mon = &self.arena.actors[oracle];
        if !mon.is_peaceful {
            let who = monnam_cap(&self.monster_view(oracle), self.locale);
            say(events, &LoreLine::InNoMood(&who).text(self.locale));
        } else if self.money_cnt() == 0 {
            say(events, &LoreLine::NoGold.text(self.locale));
        } else {
            self.ask_consultation(oracle, false);
        }
    }

    /// What a consultation costs her at her level.
    // C: part of rumors.c doconsult
    pub(crate) fn consultation_cost(&self, major: bool) -> i64 {
        match major {
            true => MAJOR_BASE + MAJOR_PER_LEVEL * i64::from(self.hero_level()),
            false => MINOR_COST,
        }
    }

    /// Her answer to the offer of the minor or the `major` consultation.
    // C: rumors.c doconsult
    pub(crate) fn answer_consultation(
        &mut self,
        oracle: ActorId,
        major: bool,
        reply: &Reply,
        events: &mut Vec<GameEvent>,
    ) {
        let umoney = self.money_cnt();
        let cost = self.consultation_cost(major);
        match (major, reply) {
            (false, Reply::Yes) if umoney < cost => {
                say(events, &LoreLine::NotEnoughGold.text(self.locale));
            }
            (_, Reply::Yes) => self.consults(oracle, umoney.min(cost), major, events),
            (false, Reply::No) => {
                let oracles = &self.progress.history.oracles;
                let none = oracles.count() == 1 || oracles.file == OracleFile::Failed;
                if umoney > MINOR_COST && !none {
                    self.ask_consultation(oracle, true);
                }
            }
            _ => {}
        }
    }

    /// She pays `u_pay` and is told. The first of either kind gives
    /// experience, less of it after the other kind.
    // C: rumors.c doconsult
    fn consults(&mut self, oracle: ActorId, u_pay: i64, major: bool, events: &mut Vec<GameEvent>) {
        self.money2mon(oracle, u_pay, events);
        let history = &self.progress.history;
        let (had_minor, had_major) = (history.minor_oracle, history.major_oracle);
        if !had_major && !had_minor {
            self.record_achievement(ACH_ORCL as i8);
        }
        let mut add_xpts = 0; // first oracle of each type gives experience points
        if major {
            let cheapskate = u_pay < self.consultation_cost(true);
            self.outoracle(cheapskate, events);
            if !cheapskate && !had_major {
                add_xpts = u_pay / if had_minor { 25 } else { 10 };
            }
            // ~100 pts if very 1st, ~40 pts if minor already done
            self.progress.history.major_oracle = true;
            self.exercise(Attr::Wis, !cheapskate, events);
        } else {
            self.oracles_rumor(events);
            if !had_minor {
                add_xpts = u_pay / if had_major { 25 } else { 10 };
            }
            // 5 pts if very 1st, or 2 pts if major already done
            self.progress.history.minor_oracle = true;
        }
        if add_xpts != 0 {
            more_experienced(&mut self.progress, add_xpts as u64, u_pay / 50);
            self.newexplevel(events);
        }
        self.scheduler.hero_act(NORMAL_SPEED);
    }

    /// C `outoracle(special, TRUE)`: an oracle on a page, the `special` one
    /// for a cheapskate; no other is told twice. No caller of C asks for one
    /// that is not Delphi's.
    // C: rumors.c outoracle
    fn outoracle(&mut self, special: bool, events: &mut Vec<GameEvent>) {
        let oracles = &mut self.progress.history.oracles;
        // C tells none once its file could not be opened, or all were told
        if oracles.file == OracleFile::Failed
            || (oracles.file == OracleFile::Loaded && oracles.count() == 0)
        {
            return;
        }
        if oracles.file == OracleFile::NotLoaded {
            oracles.load();
        }
        // loc[0] is the special oracle, the rest are normal ones
        let count = oracles.count();
        if count <= 1 && !special {
            return; // shouldn't happen
        }
        let told = if special {
            self.progress.history.oracles.loc[0]
        } else {
            let idx = self.rnd(count as u32 - 1) as usize;
            // the very last one moves into this slot
            self.progress.history.oracles.loc.swap_remove(idx)
        };
        let mut lines = vec![String::new()];
        lines.extend(ORACLES[usize::from(told)].iter().map(|l| l.to_string()));
        events.push(GameEvent::Page {
            title: LoreLine::Intones { special }.text(self.locale),
            lines,
        });
    }
}
