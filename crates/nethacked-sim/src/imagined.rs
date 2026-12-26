//! What a hallucinating hero has for a colour, a liquid or a god (C
//! do_name.c `hcolor`, `hliquid`, `rndmonnam`; pray.c `halu_gname`), drawn from the
//! display's stream at each call of C's.

use nethacked_data::display_words::{BOGUSMONS, BOGUSMONS_SIZE, HALLU_GODS, HCOLORS, HLIQUIDS};
use nethacked_data::monsters::{get_monster_species, pmname, MonGender};
use nethacked_data::{get_pantheon_for_role, MonsterSpeciesId, RoleId};
use nethacked_i18n::monnam::display::{DisplaySource, Helper, Word};
use nethacked_i18n::Imagined;
use nethacked_types::Alignment;

use crate::display::DisplayStream;
use crate::events::GameEvent;
use crate::grave::get_rnd_line;
use crate::world::{say, SimulationWorld};

/// The true word of a line whose C has none: `hcolor((char *) 0)`.
const NO_COLORPREF: &str = "ultraviolet";

impl DisplayStream {
    /// One of the first `count` words, `count` possibly one past `words` for
    /// the true word; a replay finds the recorded word among them.
    fn word_of(&self, helper: Helper, words: &[&str], count: usize) -> Option<usize> {
        match self.recorded(helper) {
            Some(word) => words.iter().position(|w| *w == word.text),
            None => Some(self.rn2(count as u32) as usize).filter(|i| *i < words.len()),
        }
    }
}

/// C `randrole(TRUE)`.
// C: role.c randrole
fn randrole(display: &dyn DisplaySource) -> RoleId {
    RoleId::ALL[display.rn2(RoleId::ALL.len() as u32) as usize]
}

/// C `halu_gname` of a hallucinating hero.
// C: part of `halu_gname` (pray.c)
pub(crate) fn halu_gname(display: &dyn DisplaySource) -> String {
    if let Some(word) = display.recorded(Helper::HaluGname) {
        return word.text;
    }
    // Priests have no gods of their own
    let which = loop {
        let which = randrole(display);
        if which != RoleId::Priest {
            break which;
        }
    };
    let gods = get_pantheon_for_role(which);
    match display.rn2(9) {
        0 | 1 => gods.lawful.name,
        2 | 3 => gods.neutral.name,
        4 | 5 => gods.chaotic.name,
        6 | 7 => HALLU_GODS[display.rn2(HALLU_GODS.len() as u32) as usize].into(),
        _ => "Moloch".into(),
    }
}

/// C `MD_PAD_BOGONS` (global.h).
const MD_PAD_BOGONS: usize = 20;

/// C `bogon_codes[]` (do_name.c): the prefixes of dat/bogusmon.txt.
const BOGON_CODES: &str = "-_+|=";

/// C `bogusmon(buf, code)`: a made-up monster and its prefix code.
// C: do_name.c bogusmon
pub(crate) fn bogusmon(display: &dyn DisplaySource) -> (&'static str, Option<char>) {
    let rng = |n| display.rn2(n);
    let line = get_rnd_line(BOGUSMONS, BOGUSMONS_SIZE, rng, MD_PAD_BOGONS);
    match line.chars().next() {
        None => ("bogon", None),
        Some(c) if BOGON_CODES.contains(c) => (&line[1..], Some(c)),
        Some(_) => (line, None),
    }
}

/// C `rndmonnam(code)`: any monster that is not one of a kind, or a made-up
/// one with its code.
// C: do_name.c rndmonnam
pub(crate) fn rndmonnam(display: &dyn DisplaySource) -> Word {
    const BOGUSMONSIZE: u32 = 100; // arbitrary
    let special_pm = u32::from(MonsterSpeciesId::LONG_WORM_TAIL.0); // SPECIAL_PM
    if let Some(word) = display.recorded(Helper::RndMonNam) {
        return word;
    }
    let own_name = |name: u32| {
        let ptr = get_monster_species(MonsterSpeciesId(name as u16));
        ptr.flags.contains(&"pname") || ptr.gen_flags.contains(&"nogen")
    };
    let name = loop {
        let name = display.rn2(special_pm + BOGUSMONSIZE);
        if name >= special_pm || !own_name(name) {
            break name;
        }
    };
    let (text, code) = match name >= special_pm {
        true => bogusmon(display),
        false => {
            let gender = match display.rn2(2) {
                0 => MonGender::Male,
                _ => MonGender::Female,
            };
            (pmname(MonsterSpeciesId(name as u16), gender), None)
        }
    };
    Word {
        text: text.into(),
        code,
    }
}

impl SimulationWorld {
    /// C `rndmonnam((char *) 0)`, for a hallucinating hero.
    // C: do_name.c rndmonnam
    pub(crate) fn rndmonnam(&self) -> String {
        self.display.source().rndmonnam().text
    }

    /// C `Hallucination ? rndmonnam((char *) 0) : truth`.
    // C: do_name.c rndmonnam
    pub(crate) fn rndmonnam_or(&self, truth: &str) -> String {
        match self.hallucination() {
            true => self.rndmonnam(),
            false => truth.into(),
        }
    }

    /// C `hcolor(colorpref)`.
    // C: do_name.c hcolor
    pub(crate) fn hcolor<'a>(&self, colorpref: &'a str) -> Imagined<'a> {
        let index = match self.hallucination() {
            true => self.display.word_of(Helper::HColor, HCOLORS, HCOLORS.len()),
            false => None,
        };
        Imagined::color(colorpref, index)
    }

    /// C `hcolor((char *) 0)`: a random colour, whatever she sees.
    // C: do_name.c hcolor
    pub(crate) fn any_hcolor(&self) -> Imagined<'static> {
        let index = self.display.word_of(Helper::HColor, HCOLORS, HCOLORS.len());
        Imagined::color(NO_COLORPREF, index)
    }

    /// C `hliquid(liquidpref)`: the true liquid is one of the choices, and
    /// the only one once the game is over.
    // C: do_name.c hliquid
    pub(crate) fn hliquid<'a>(&self, liquidpref: &'a str) -> Imagined<'a> {
        let hallucinate = self.hallucination() && self.game_end().is_none();
        let index = match hallucinate {
            true => self
                .display
                .word_of(Helper::HLiquid, HLIQUIDS, HLIQUIDS.len() + 1),
            false => None,
        };
        Imagined::liquid(liquidpref, index)
    }

    /// `line`, a fixed one that names the liquid `truth`, with `hliquid`'s.
    pub(crate) fn say_hliquid(&self, line: &str, truth: &str, events: &mut Vec<GameEvent>) {
        say(events, &self.hliquid(truth).in_line(line, self.locale));
    }

    /// `line`, a fixed one that names the colour `truth`, with `hcolor`'s.
    pub(crate) fn say_hcolor(&self, line: &str, truth: &str, events: &mut Vec<GameEvent>) {
        say(events, &self.hcolor(truth).in_line(line, self.locale));
    }

    /// C `halu_gname(alignment)`: the god's name for priests and minions;
    /// `None` is C's `A_NONE`.
    // C: pray.c halu_gname
    pub(crate) fn halu_gname(&self, alignment: Option<Alignment>) -> String {
        match self.hallucination() {
            true => self.display.source().halu_gname(),
            false => self.align_gname(alignment),
        }
    }
}
