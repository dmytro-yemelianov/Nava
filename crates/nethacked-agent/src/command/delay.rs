//! The turns of the armor's delay before a command: C's loop reads no key while they pass.

use nethacked_sim::{ActionAst, GameEvent};

use crate::command::{Command, Reply};
use crate::message_types::Said;
use crate::session::AgentSession;

impl AgentSession {
    /// `run` of `cmd` once the armor's delay is over, also for a command that gives the engine
    /// no step or asks first: it sees the world after the delay. What the delay said stands
    /// before the command's own lines. If the command asks, the delay is a `Done` of its own
    /// and [`Self::take_client_again`] gives `typed`, the command as it was typed. If a turn of
    /// the delay asks or ends the game, the command was never read.
    // C: allmain.c moveloop_core
    pub(crate) fn after_armor_delay(
        &mut self,
        typed: Command,
        cmd: Command,
        run: impl FnOnce(&mut Self, Command) -> Reply,
    ) -> Reply {
        // a wait is one of the delay's turns; a digit and `m` belong to the command behind them
        let passes = matches!(
            cmd,
            Command::Wait | Command::Answer | Command::Count(_) | Command::Reqmenu
        );
        if passes || !self.world().armor_delay_runs() {
            return run(self, cmd);
        }
        let (events, said) = self.pass_armor_delay();
        let world = self.world();
        if world.pending.is_some() || self.view().game_over() {
            (self.count, self.menu_prefix) = (0, false);
            return self.delay_done(events, said);
        }
        let ring = self.ring.clone();
        match run(self, cmd) {
            Reply::Ask(_) => {
                self.ring = ring; // it asks again
                self.after_delay = Some(typed);
                self.delay_done(events, said)
            }
            reply => self.behind_delay(events, said, reply),
        }
    }

    fn pass_armor_delay(&mut self) -> (Vec<GameEvent>, Said) {
        let (mut events, mut said) = (Vec::new(), Said::default());
        while self.world().armor_delay_runs() {
            let lines = self.step_lines(ActionAst::Wait);
            said.extend(self.with_places(lines));
            events.append(&mut self.last_events);
        }
        self.remember_lines(&said.lines);
        (events, said)
    }

    fn delay_done(&mut self, events: Vec<GameEvent>, said: Said) -> Reply {
        self.set_last_events(events);
        let messages = self.keep_places(said);
        Reply::Done {
            events: self.last_events.clone(),
            messages,
            observation: self.get_observation(),
        }
    }

    /// `reply` with the delay's events and lines before its own. A refusal is a line after
    /// them, for time has passed.
    fn behind_delay(&mut self, mut events: Vec<GameEvent>, mut said: Said, reply: Reply) -> Reply {
        match reply {
            Reply::Done {
                events: mut own,
                messages,
                ..
            } => {
                events.append(&mut own);
                said.extend(self.with_places(messages));
            }
            Reply::Refused { message } => {
                let lines = (!message.is_empty()).then_some(message);
                said.extend(Said {
                    lines: lines.into_iter().collect(),
                    ..Said::default()
                });
            }
            other => return other,
        }
        self.delay_done(events, said)
    }
}
