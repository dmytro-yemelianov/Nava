//! The source of the display stream's draws (C rnd.c `rn2_on_display_rng`)
//! that a [`MonsterView`](super::MonsterView) carries, so that a name made
//! over `&self` can draw an imagined word where C draws it, in `x_monnam`.
//!
//! A view holds no drawn word: each call of `x_monnam` draws for itself.
//!
//! - Clone: a [`DisplayHandle`] and its clones draw from one stream.
//! - Save: a view is never saved; the world saves the stream.
//! - Equality: the source is no fact about the monster, so any two handles
//!   are equal and views compare by their facts.
//! - A handle that was never attached (`default`) draws 0.

use std::fmt;
use std::sync::Arc;

/// The word helpers whose results a trace records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Helper {
    HColor,
    HLiquid,
    RndMonNam,
    HaluGname,
    TrapName,
    NameFloorObj,
    DoOname,
}

impl Helper {
    /// The name in a trace's `word` record.
    pub fn name(self) -> &'static str {
        match self {
            Helper::HColor => "hcolor",
            Helper::HLiquid => "hliquid",
            Helper::RndMonNam => "rndmonnam",
            Helper::HaluGname => "halu_gname",
            Helper::TrapName => "trapname",
            Helper::NameFloorObj => "namefloorobj",
            Helper::DoOname => "do_oname",
        }
    }
}

/// A recorded result of a helper: its text, and `rndmonnam`'s code.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Word {
    pub text: String,
    pub code: Option<char>,
}

/// C `bogon_codes[]` (do_name.c): the prefixes of dat/bogusmon.txt.
const BOGON_CODES: &str = "-_+|=";

/// C `bogon_is_pname(code)`: the code of a made-up monster marks a personal
/// name, which takes no article.
// C: do_name.c bogon_is_pname
pub fn bogon_is_pname(code: Option<char>) -> bool {
    matches!(code, Some('-' | '+' | '='))
}

impl Word {
    /// The name on a `line` of dat/bogusmon.txt, without makedefs' padding,
    /// and its prefix code.
    // C: rumors.c unpadline; do_name.c bogusmon
    pub fn of_bogon(line: &'static str) -> (&'static str, Option<char>) {
        let line = line.trim_end_matches('_');
        match line.chars().next() {
            Some(c) if BOGON_CODES.contains(c) => (&line[1..], Some(c)),
            _ => (line, None),
        }
    }
}

/// The display's stream.
pub trait DisplaySource: Send + Sync {
    /// `0..x`; 0 for `x == 0`.
    fn rn2(&self, x: u32) -> u32;

    /// The word that a replayed trace has for this call of `helper`; `None`
    /// when the words are not replayed and the helper draws.
    fn recorded(&self, _helper: Helper) -> Option<Word> {
        None
    }

    /// C `halu_gname` of a hallucinating hero.
    fn halu_gname(&self) -> String;

    /// C `rndmonnam(code)`.
    fn rndmonnam(&self) -> Word;
}

/// A shared reference to the display's stream.
#[derive(Clone, Default)]
pub struct DisplayHandle(Option<Arc<dyn DisplaySource>>);

impl DisplayHandle {
    pub fn new(source: Arc<dyn DisplaySource>) -> Self {
        Self(Some(source))
    }
}

impl DisplaySource for DisplayHandle {
    fn rn2(&self, x: u32) -> u32 {
        self.0.as_ref().map_or(0, |source| source.rn2(x))
    }

    fn recorded(&self, helper: Helper) -> Option<Word> {
        self.0.as_ref().and_then(|source| source.recorded(helper))
    }

    fn halu_gname(&self) -> String {
        let source = self.0.as_ref();
        source.map_or_else(|| "Moloch".into(), |source| source.halu_gname())
    }

    fn rndmonnam(&self) -> Word {
        let source = self.0.as_ref();
        source.map_or_else(Word::default, |source| source.rndmonnam())
    }
}

impl fmt::Debug for DisplayHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DisplayHandle")
    }
}

impl PartialEq for DisplayHandle {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for DisplayHandle {}
