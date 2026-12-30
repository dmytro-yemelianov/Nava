//! The turns in which C's loop reads no key: the hero is busy or helpless (`multi < 0`),
//! as after putting on armor, a prayer, `#turn`, sleep or paralysis. They are played in the
//! call that began them.

use nethacked_sim::{ActionAst, GameEvent};

use crate::command::{Command, Reply};
use crate::message_types::Said;
use crate::session::AgentSession;

/// The turns after which the loop gives up: no helplessness of C's is as long.
const MOST: u32 = 10_000;

impl AgentSession {
    /// `run` of `cmd` when the game reads a key. A game taken up while the hero is helpless
    /// (a step, a staged scene) has its turns played first, so the command sees the world
    /// after them: what they said stands before the command's own lines. If the command asks,
    /// they are a `Done` of their own and [`Self::take_client_again`] gives `typed`, the
    /// command as it was typed. If one of them asks or ends the game, the command was never
    /// read. The turns that the command itself leaves the hero helpless for follow it in the
    /// same reply.
    // C: allmain.c moveloop_core
    pub(crate) fn when_a_key_is_read(
        &mut self,
        typed: Command,
        cmd: Command,
        run: impl FnOnce(&mut Self, Command) -> Reply,
    ) -> Reply {
        // a digit and `m` belong to the command behind them
        if matches!(cmd, Command::Count(_) | Command::Reqmenu) {
            return run(self, cmd);
        }
        // a wait is one of the turns, and an answer is no command
        let passes = matches!(cmd, Command::Wait | Command::Answer);
        let helpless = self.world().reads_no_key();
        if passes && helpless {
            return run(self, cmd);
        }
        if !helpless {
            let reply = run(self, cmd);
            return self.then_helpless(reply);
        }
        let (events, said) = self.pass_helpless();
        if self.world().pending.is_some() || self.view().game_over() {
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
            reply => {
                let reply = self.behind_delay(events, said, reply);
                self.then_helpless(reply)
            }
        }
    }

    /// `reply` with the turns after it in which no key is read.
    fn then_helpless(&mut self, reply: Reply) -> Reply {
        match reply {
            Reply::Done {
                mut events,
                messages,
                ..
            } if self.world().reads_no_key() => {
                let mut said = self.with_places(messages);
                let (more, then) = self.pass_helpless();
                events.extend(more);
                said.extend(then);
                self.delay_done(events, said)
            }
            reply => reply,
        }
    }

    fn pass_helpless(&mut self) -> (Vec<GameEvent>, Said) {
        let (mut events, mut said) = (Vec::new(), Said::default());
        for _ in 0..MOST {
            if !self.world().reads_no_key() {
                break;
            }
            let lines = self.step_lines(ActionAst::Wait);
            said.extend(self.with_places(lines));
            // the window of a pile the engine's `check_here` looked at
            said.lines.extend(self.world_mut().here_window());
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
