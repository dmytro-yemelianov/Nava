//! The display's random stream (C rnd.c `rn2_on_display_rng`), apart from the
//! game's: what a hallucinating hero imagines draws from it only, and a draw
//! of it moves no draw of the game's. Seeded from the game's seed, without a
//! draw, and saved with the game. A level's `reseed_random` reseeds neither.
//!
//! [`DisplayStream`] is the world's: cloning it copies the stream. A
//! [`DisplayHandle`] shares it, so that a name made over `&self` can draw.
//! A replay (feature `oracle`) answers the word helpers from the trace's
//! `word` records instead: [`DisplayStream::replay_words`].

use std::sync::{Arc, Mutex, MutexGuard};

use nethacked_data::display_words::{BOGUSMONS, BOGUSMONS_SIZE};
use nethacked_i18n::monnam::display::{DisplayHandle, DisplaySource, Helper, Word};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::grave::get_rnd_line;

/// The ChaCha stream number of the display's draws; the game's is 0.
const DISPLAY_STREAM: u64 = 1;

/// C `MD_PAD_BOGONS` (global.h).
const MD_PAD_BOGONS: usize = 20;

/// C `bogon_codes[]` (do_name.c): the prefixes of dat/bogusmon.txt.
const BOGON_CODES: &str = "-_+|=";

#[derive(Debug, Clone)]
struct State {
    rng: ChaCha8Rng,
    #[cfg(feature = "oracle")]
    words: Option<replay::Words>,
}

#[derive(Debug)]
struct Shared(Mutex<State>);

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        // a draw cannot leave the state half made
        self.0.lock().unwrap_or_else(|poison| poison.into_inner())
    }
}

impl DisplaySource for Shared {
    fn rn2(&self, x: u32) -> u32 {
        match x {
            0 => 0,
            _ => self.state().rng.random_range(0..x),
        }
    }

    #[cfg(feature = "oracle")]
    fn recorded(&self, helper: Helper) -> Option<Word> {
        self.state().words.as_mut().map(|words| words.next(helper))
    }

    fn halu_gname(&self) -> String {
        crate::imagined::halu_gname(self)
    }
}

/// The world's display stream.
#[derive(Debug)]
pub struct DisplayStream(Arc<Shared>);

impl DisplayStream {
    pub fn new(seed: u64) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        rng.set_stream(DISPLAY_STREAM);
        Self::of(rng)
    }

    fn of(rng: ChaCha8Rng) -> Self {
        let state = State {
            rng,
            #[cfg(feature = "oracle")]
            words: None,
        };
        Self(Arc::new(Shared(Mutex::new(state))))
    }

    /// A handle that draws from this stream.
    pub fn handle(&self) -> DisplayHandle {
        DisplayHandle::new(self.0.clone())
    }

    /// C `rn2_on_display_rng(x)`.
    // C: rnd.c rn2_on_display_rng
    pub fn rn2(&self, x: u32) -> u32 {
        self.0.rn2(x)
    }

    /// C `rnd_on_display_rng(x)`: `1..=x`.
    // C: rnd.c rnd_on_display_rng
    pub fn rnd(&self, x: u32) -> u32 {
        self.rn2(x) + 1
    }

    /// The word a replayed trace has for this call of `helper`.
    pub(crate) fn recorded(&self, helper: Helper) -> Option<Word> {
        self.0.recorded(helper)
    }

    /// The stream as the word helpers read it.
    pub(crate) fn source(&self) -> &dyn DisplaySource {
        &*self.0
    }

    /// C `bogusmon(buf, code)`: a made-up monster and its prefix code.
    // C: do_name.c bogusmon
    pub(crate) fn bogusmon(&self) -> (&'static str, Option<char>) {
        let rng = |n| self.rn2(n);
        let line = get_rnd_line(BOGUSMONS, BOGUSMONS_SIZE, rng, MD_PAD_BOGONS);
        match line.chars().next() {
            None => ("bogon", None),
            Some(c) if BOGON_CODES.contains(c) => (&line[1..], Some(c)),
            Some(_) => (line, None),
        }
    }
}

/// A copy of the stream, not a second handle to it.
impl Clone for DisplayStream {
    fn clone(&self) -> Self {
        let state = self.0.state().clone();
        Self(Arc::new(Shared(Mutex::new(state))))
    }
}

impl Default for DisplayStream {
    fn default() -> Self {
        Self::new(0)
    }
}

impl Serialize for DisplayStream {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.state().rng.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for DisplayStream {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        ChaCha8Rng::deserialize(deserializer).map(Self::of)
    }
}

#[cfg(feature = "oracle")]
mod replay {
    use std::collections::VecDeque;

    use super::{DisplayStream, Helper, Word};

    /// The `word` records of a trace that are still to come.
    #[derive(Debug, Clone, Default)]
    pub(super) struct Words {
        left: VecDeque<(Helper, Word)>,
        /// The first call that the records could not answer.
        difference: Option<String>,
    }

    impl Words {
        pub(super) fn next(&mut self, asked: Helper) -> Word {
            let found = match self.left.front() {
                Some((helper, _)) if *helper == asked => return self.take(),
                Some((helper, word)) => format!("{} {:?}", helper.name(), word.text),
                None => "no record".into(),
            };
            let asked = asked.name();
            let line = format!("word records: the engine asks {asked}, C has {found}");
            self.difference.get_or_insert(line);
            Word::default()
        }

        fn take(&mut self) -> Word {
            self.left
                .pop_front()
                .map(|(_, word)| word)
                .unwrap_or_default()
        }
    }

    impl DisplayStream {
        /// The word helpers answer from `records`, in their order.
        pub fn replay_words(&self, records: Vec<(Helper, Word)>) {
            let words = Words {
                left: records.into(),
                difference: None,
            };
            self.0.state().words = Some(words);
        }

        /// The first call the records could not answer, and how many records
        /// are left.
        pub fn word_replay_state(&self) -> (Option<String>, usize) {
            let state = self.0.state();
            state.words.as_ref().map_or((None, 0), |words| {
                (words.difference.clone(), words.left.len())
            })
        }
    }
}
