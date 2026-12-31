//! The replay tape: the recorded C draws a world takes in place of its own.

use std::collections::VecDeque;

use super::RawGen;
use crate::world::SimulationWorld;

/// `rng <func>(<args>)=<result> @<caller> <file>:<line>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draw {
    pub func: String,
    pub args: Vec<i64>,
    pub result: i64,
    /// `<caller> <file>:<line>`, e.g. `doopen_indir lock.c:904`.
    pub site: String,
}

impl Draw {
    /// The C source file of the call site, e.g. `lock.c`.
    pub fn file(&self) -> &str {
        let at = self.site.rsplit(' ').next().unwrap_or("");
        at.split(':').next().unwrap_or("")
    }

    fn call(&self) -> String {
        format!("{}({})", self.func, join(&self.args))
    }
}

fn join(args: &[i64]) -> String {
    let args: Vec<String> = args.iter().map(i64::to_string).collect();
    args.join(",")
}

/// The C draws a replay still has to take (`None`: no tape attached).
#[derive(Debug, Clone, Default)]
pub(crate) struct Tape {
    draws: Option<VecDeque<Draw>>,
    /// The world's own generator goes on after the last draw.
    open: bool,
    /// A draw that does not match unwinds with a [`TapeMiss`] instead of
    /// panicking (no message), for a replay that reports it.
    soft: bool,
    /// The draws taken so far.
    taken: usize,
    /// The draws are made from raw numbers and written down (a level replay).
    gen: Option<Box<RawGen>>,
}

/// What a soft tape unwinds with when Rust's draw is not C's next one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TapeMiss {
    /// The Rust draw and the place it was made.
    pub rust: String,
    /// C's next draw, `None` when C has none left.
    pub c: Option<Draw>,
}

impl Tape {
    /// A tape that unwinds with a [`TapeMiss`] at a draw that is not C's.
    pub(crate) fn soft(draws: VecDeque<Draw>) -> Self {
        Tape {
            draws: Some(draws),
            soft: true,
            ..Tape::default()
        }
    }

    /// The draws not taken yet, `None` without a tape.
    pub(crate) fn draws(&self) -> Option<&VecDeque<Draw>> {
        self.draws.as_ref()
    }

    /// The next C draw, if a tape is attached.
    ///
    /// # Panics
    ///
    /// Panics with the Rust caller and the C site when the next draw is
    /// another call, or when a tape that is not open is used up.
    #[track_caller]
    pub(crate) fn take(&mut self, func: &str, args: &[i64]) -> Option<i64> {
        if let Some(gen) = self.gen.as_mut() {
            let (value, logged) = gen.take(func, args, std::panic::Location::caller());
            self.taken += usize::from(logged);
            crate::stubs::tape_gave(self.taken);
            return Some(value);
        }
        let draws = self.draws.as_mut()?;
        if draws.is_empty() && self.open {
            return None;
        }
        let at = std::panic::Location::caller();
        let rust = format!("{func}({})", join(args));
        let Some(d) = draws.pop_front() else {
            if self.soft {
                let rust = format!("{rust} at {at}");
                std::panic::resume_unwind(Box::new(TapeMiss { rust, c: None }));
            }
            panic!("tape: Rust drew {rust} at {at}; C has no draw left");
        };
        if d.func != func || d.args != args {
            if self.soft {
                let rust = format!("{rust} at {at}");
                std::panic::resume_unwind(Box::new(TapeMiss { rust, c: Some(d) }));
            }
            panic!(
                "tape: Rust drew {rust} at {at}; C drew {}={} at {}",
                d.call(),
                d.result,
                d.site
            );
        }
        self.taken += 1;
        crate::stubs::tape_gave(self.taken);
        Some(d.result)
    }

    /// The draws taken so far.
    pub(crate) fn taken(&self) -> usize {
        self.taken
    }
}

/// The world's replay state: the tape and the raw draws.
#[derive(Debug, Clone, Default)]
pub(crate) struct Replay {
    pub(crate) tape: Tape,
    pub(crate) raw: RawDraws,
    /// The stubs entered since the last take (M5a X1).
    pub(crate) entered: crate::stubs::StubLog,
}

/// Raw 64-bit draws that stand in for the world's primitive draw.
#[derive(Debug, Clone, Default)]
pub(crate) struct RawDraws(VecDeque<u64>);

impl RawDraws {
    pub(crate) fn next(&mut self) -> Option<u64> {
        self.0.pop_front()
    }
}

impl SimulationWorld {
    /// Takes `other`'s whole world and keeps this one's tape: a test's stand-in for an engine
    /// that makes C's level.
    pub fn adopt(&mut self, other: SimulationWorld) {
        let replay = std::mem::take(&mut self.replay);
        *self = other;
        self.replay = replay;
    }

    /// Raw 64-bit draws: while any are left, rn2(x) is C's RND(x) = next % x
    /// and rnd(x) = next % x + 1; the wrappers draw through them as usual.
    /// A tape, if attached, still wins.
    pub fn attach_raw(&mut self, raw: Vec<u64>) {
        self.replay.raw = RawDraws(raw.into());
    }

    /// Replays `draws`: from now on each C-named draw (`rn2`, `rnd`, `rnl`,
    /// `d`, `rne`, `rnz`; `rn1` is `rn2`) takes the next one.
    pub fn attach_tape(&mut self, draws: Vec<Draw>) {
        self.replay.tape = Tape {
            draws: Some(draws.into()),
            open: false,
            soft: false,
            taken: 0,
            gen: None,
        };
    }

    /// [`Self::attach_tape`] that does not panic on a draw that is not C's:
    /// the call unwinds with a [`TapeMiss`] (`std::panic::catch_unwind`).
    pub fn attach_soft_tape(&mut self, draws: Vec<Draw>) {
        self.attach_tape(draws);
        self.replay.tape.soft = true;
    }

    /// The draws the attached tape has given so far.
    pub fn tape_taken(&self) -> usize {
        self.replay.tape.taken
    }

    /// [`Self::attach_tape`], and the world's own draws after the last one: for
    /// a command whose rest (the monsters' moves) is not the trace's.
    pub fn attach_open_tape(&mut self, draws: Vec<Draw>) {
        self.attach_tape(draws);
        self.replay.tape.open = true;
    }

    /// The draws of the tape are made from `gen`'s raw numbers and written down (a level
    /// replay).
    pub fn attach_raw_gen(&mut self, gen: RawGen) {
        self.replay.tape.gen = Some(Box::new(gen));
    }

    /// The raw numbers [`Self::attach_raw_gen`] attached, with what was drawn from them.
    pub fn take_raw_gen(&mut self) -> Option<RawGen> {
        self.replay.tape.gen.take().map(|gen| *gen)
    }

    /// Draws of the attached tape not taken yet (0 without a tape).
    pub fn tape_left(&self) -> usize {
        self.replay.tape.draws.as_ref().map_or(0, VecDeque::len)
    }
}
