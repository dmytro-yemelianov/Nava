//! `^A` and a count for the commands whose prompts the session asks: the engine keeps them as
//! words: the command, whether `m` stood before it, and for `^A` the answers typed, which C
//! keeps with the command and gives again.

use nethacked_sim::ecmd::Typed;
use nethacked_sim::ActionAst;
use nethacked_types::Direction;

use crate::arms::fire_asks_what;
use crate::command::{Answer, Command, Reply};
use crate::session::AgentSession;

/// The words the engine keeps for `cmd`; `None` for what C's `rhack` has no command for.
// C: part of cmd.c rhack
fn words(cmd: &Command, menu: bool, answers: &[Answer]) -> Option<String> {
    use Command::*;
    let own = matches!(
        cmd,
        Answer | Count(_) | Reqmenu | Repeat | Disclose | Save | Quit | Itemmenu(_)
    );
    if own {
        return None;
    }
    serde_json::to_string(&(cmd, menu, answers)).ok()
}

fn parsed(words: &str) -> Option<(Command, bool, Vec<Answer>)> {
    serde_json::from_str(words).ok()
}

impl AgentSession {
    /// The command `^A` runs when the last one is the session's, with the answers it had:
    /// `None` leaves it to the engine.
    // C: cmd.c do_repeat
    pub(crate) fn repeated_command(&mut self) -> Option<(Command, Vec<Answer>)> {
        if let Some(&ActionAst::Fire(dir)) = self.world().repeated_action() {
            // a polearm or a whip is applied, or swapped to, by the engine
            let w = self.world();
            let applies = w.fire_applies().is_some() || w.fireassist(dir).is_some();
            if fire_asks_what(w) && !applies {
                self.record_fire(dir);
            }
        }
        let (cmd, menu, answers) = self.world().repeated_client().and_then(parsed)?;
        self.menu_prefix |= menu;
        let anew = cmd == Command::Fire && fire_asks_what(self.world());
        Some((cmd, if anew { Vec::new() } else { answers }))
    }

    /// The engine repeats an `f` toward `dir` while there is something to throw; what asks for
    /// it is the session's.
    // C: dothrow.c dofire
    fn record_fire(&mut self, dir: Direction) {
        if let Some(words) = words(&Command::Fire, false, &[Answer::Direction(dir)]) {
            self.world_mut().record_client(words);
        }
    }

    /// [`Self::act_queue`]; `^A` leaves what it repeats as it was, unless fire-assist queued
    /// commands, which come after it and are recorded themselves.
    // C: cmd.c do_repeat (repeat_copy)
    pub(crate) fn act_repeatable(
        &mut self,
        steps: Vec<ActionAst>,
        shotlimit: Option<u32>,
        repeated: bool,
    ) -> Reply {
        let throws = |a: &ActionAst| matches!(a, ActionAst::Fire(_) | ActionAst::FireRefill { .. });
        let stays = repeated && steps.iter().all(throws);
        let kept = self.world().repeated_client().filter(|_| stays);
        let kept = kept.map(str::to_owned);
        let last = steps.last().cloned();
        let reply = self.act_queue(steps, shotlimit);
        // with a count the engine was given a `t`, but `f` is what `^A` repeats
        let thrown = matches!(
            self.world().repeated_action(),
            Some(ActionAst::Throw { .. })
        );
        if let (Some(ActionAst::Fire(dir)), true) = (last, thrown) {
            self.record_fire(dir);
        }
        if let Some(words) = kept {
            self.world_mut().record_client(words);
        }
        reply
    }

    /// Whether `^A` would run `^P`, which the frontend shows itself.
    // C: cmd.c do_repeat
    pub fn repeats_prevmsg(&self) -> bool {
        let kept = self.world().repeated_client().and_then(parsed);
        kept.is_some_and(|(cmd, ..)| cmd == Command::PrevMsg)
    }

    /// `cmd` with `answers` is what `^A` repeats from now on; a step it gives the engine takes its place.
    // C: cmd.c rhack
    pub fn record_command(&mut self, cmd: &Command, answers: &[Answer]) {
        self.end_count_mode();
        if let Some(words) = words(cmd, self.menu_prefix, answers) {
            self.world_mut().record_client(words);
        }
    }

    /// What the engine counts for a command: the step's own action, or the command itself
    /// when it asked for something, to be asked again each time.
    // C: cmd.c parse
    pub(crate) fn counted_as(&self, cmd: &Command, asked: bool, action: Typed) -> Typed {
        match words(cmd, self.menu_prefix, &[]).filter(|_| asked) {
            Some(words) => Typed::Client(words),
            None => action,
        }
    }

    /// The command that the rest of its count runs once more, or that asks once the armor's
    /// delay is over, given once: the frontend runs it as if it were typed. The session does
    /// not count it again.
    // C: allmain.c moveloop_core
    pub fn take_client_again(&mut self) -> Option<Command> {
        if let Some(cmd) = self.after_delay.take() {
            return Some(cmd);
        }
        let (cmd, menu, _) = self.client_again.take().and_then(|w| parsed(&w))?;
        self.menu_prefix |= menu;
        self.rerun = Some(cmd.clone());
        Some(cmd)
    }

    /// Whether `cmd`, whose question waits, is run for the rest of a count, and if so whether
    /// the `m` waits with it. A host that keeps the question for another session keeps this.
    pub fn waiting_again(&self, cmd: &Command) -> Option<bool> {
        (self.rerun.as_ref() == Some(cmd)).then_some(self.menu_prefix)
    }

    /// `cmd` is asked again in a new session, as [`Self::waiting_again`] said of it.
    pub fn wait_again(&mut self, cmd: &Command, menu: bool) {
        self.rerun = Some(cmd.clone());
        self.menu_prefix |= menu;
    }

    /// The rerun of a counted command came to nothing: its count is over.
    // C: allmain.c moveloop_core (a command that takes no time is not repeated)
    pub(crate) fn end_rerun(&mut self, reply: &Reply) {
        let idle = matches!(reply, Reply::Refused { .. });
        if idle {
            let done = Typed::Client(String::new());
            self.world_mut().count_command(done, 0);
        }
    }
}
