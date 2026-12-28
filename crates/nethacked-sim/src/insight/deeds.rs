//! `#conduct`: the conducts she kept or broke, and under them the
//! achievements. The end of the game shows the same page in the past tense.

use nethacked_i18n::{Deed, Messages};
use nethacked_types::Locale;

use super::Enlightenment;
use crate::events::GameEvent;
use crate::world::SimulationWorld;

/// C's `plur`.
fn plur(n: u32) -> &'static str {
    if n == 1 {
        ""
    } else {
        "s"
    }
}

impl SimulationWorld {
    /// `#conduct`.
    // C: insight.c doconduct
    pub(super) fn doconduct(&mut self, events: &mut Vec<GameEvent>) {
        if self.wizard() {
            self.ascension_goes_last();
        }
        events.push(self.show_conduct(false));
    }

    /// The page of conducts and achievements; `last` is the game's end.
    // C: insight.c show_conduct
    pub fn show_conduct(&self, last: bool) -> GameEvent {
        let mut page = Enlightenment::new(last);
        for deed in self.conducts_to_tell() {
            match self.locale {
                Locale::En => conduct_en(deed, &mut page),
                Locale::Uk => page.out(&Messages::conduct_uk(deed, last)),
            }
        }
        self.show_achievements(&mut page);
        GameEvent::Page {
            title: Messages::conduct_title(self.locale).to_string(),
            lines: page.lines,
        }
    }

    /// What the page tells, in its order. The counts of a broken conduct are
    /// the debug mode's.
    // C: part of insight.c show_conduct
    fn conducts_to_tell(&self) -> Vec<Deed> {
        let (c, born, wizard) = (
            &self.conducts,
            &self.progress.history.roleplay,
            self.wizard(),
        );
        let rerolled = born.reroll.then_some(born.numrerolls);
        let carrying = !self.invent().is_empty();
        let mut told = vec![Deed::Rerolled(rerolled)];
        let mut tell = |when: bool, deed: Deed| {
            if when {
                told.push(deed);
            }
        };
        tell(born.blind, Deed::BornBlind);
        tell(born.deaf, Deed::BornDeaf);
        tell(born.pauper, Deed::Pauper { carrying });
        tell(born.nudist, Deed::Nudist);
        match (c.food, c.unvegan, c.unvegetarian) {
            (0, ..) => tell(true, Deed::Foodless),
            (_, 0, _) => tell(true, Deed::Vegan),
            (_, _, 0) => tell(true, Deed::Vegetarian),
            _ => {}
        }
        tell(c.atheist(), Deed::Atheist);
        tell(c.weaphit == 0 || wizard, Deed::WieldedHits(c.weaphit));
        tell(c.pacifist(), Deed::Pacifist);
        tell(c.illiterate() || wizard, Deed::Literate(c.literate));
        tell(c.pets == 0, Deed::Petless);
        tell(true, Deed::Genocides(self.num_genocides() as u32));
        tell(c.polypileless() || wizard, Deed::Polypiles(c.polypiles));
        tell(c.polyselfs == 0 || wizard, Deed::Polyselfs(c.polyselfs));
        let (all, artifacts, failed) = (c.wishes, c.wisharti, c.failed_wishes);
        let wishes = Deed::Wishes {
            all,
            artifacts,
            failed,
        };
        tell(true, wishes);
        tell(all > 0 && artifacts == 0, Deed::NoArtifactWished);
        // only if the Sokoban branch has been entered
        tell(self.sokoban_in_play(), Deed::SokobanCheats(c.sokocheat));
        told
    }
}

/// C's pieces of a line, put together by the writer of enlightenment.
// C: part of insight.c show_conduct
fn conduct_en(deed: Deed, page: &mut Enlightenment) {
    let you = "You ";
    let times = |what: &str, n: u32| format!("{what} {n} time{}", plur(n));
    match deed {
        Deed::Rerolled(None) => page.out(" Character rerolling was not enabled."),
        Deed::Rerolled(Some(0)) => page.out(" Your character was not rerolled."),
        Deed::Rerolled(Some(n)) => {
            let often = Messages::n_times(n.into(), Locale::En);
            page.out(&format!(" Your character was rerolled {often}."));
        }
        Deed::BornBlind => page.you_have_been("blind from birth"),
        Deed::BornDeaf => page.you_have_been("deaf from birth"),
        Deed::Pauper { carrying } => {
            let present = if carrying { "started" } else { "are" };
            page.msg(you, present, "started out", " without possessions", "");
        }
        Deed::Nudist => page.you_have_been("faithfully nudist"),
        Deed::Foodless => page.msg(you, "have gone", "went", " without food", ""),
        Deed::Vegan => page.you_have_x("followed a strict vegan diet"),
        Deed::Vegetarian => page.you_have_been("vegetarian"),
        Deed::Atheist => page.you_have_been("an atheist"),
        Deed::WieldedHits(0) => page.you_have_never("hit with a wielded weapon"),
        Deed::WieldedHits(n) => page.you_have_x(&times("hit with a wielded weapon", n)),
        Deed::Pacifist => page.you_have_been("a pacifist"),
        Deed::Literate(0) => page.you_have_been("illiterate"),
        Deed::Literate(n) => page.you_have_x(&times("read items or engraved", n)),
        Deed::Petless => page.you_have_never("had a pet"),
        Deed::Genocides(0) => page.you_have_never("genocided any monsters"),
        Deed::Genocides(n) => {
            let s = plur(n);
            page.you_have_x(&format!("genocided {n} type{s} of monster{s}"));
        }
        Deed::Polypiles(0) => page.you_have_never("polymorphed an object"),
        Deed::Polypiles(n) => page.you_have_x(&format!("polymorphed {n} item{}", plur(n))),
        Deed::Polyselfs(0) => page.you_have_never("changed form"),
        Deed::Polyselfs(n) => page.you_have_x(&times("changed form", n)),
        Deed::Wishes { all: 0, .. } => page.you_have_x("attempted no wishes"),
        Deed::Wishes {
            all,
            artifacts,
            failed,
        } => page.you_have_x(&(wishes_en(all, artifacts) + &failed_wishes_en(failed))),
        Deed::NoArtifactWished => {
            let what = " for any artifacts";
            page.msg(you, "have not wished", "did not wish", what, "");
        }
        Deed::SokobanCheats(0) => {
            let rules = " any of the special Sokoban rules";
            page.msg(you, "have not violated", "did not violate", rules, "");
        }
        Deed::SokobanCheats(n) => {
            let often = Messages::n_times(n.into(), Locale::En);
            let rules = format!(" the special Sokoban rules {often}");
            page.msg(you, "have violated", "violated", &rules, "");
        }
    }
}

/// "attempted 3 wishes (all for artifacts)".
// C: part of insight.c show_conduct
fn wishes_en(all: u32, artifacts: u32) -> String {
    let tried = format!("attempted {all} wish{}", if all > 1 { "es" } else { "" });
    let how_many = match artifacts {
        0 => return tried,
        1 if all == 1 => String::new(),
        2 if all == 2 => "both ".to_string(),
        n if n == all => "all ".to_string(),
        n => format!("{n} "),
    };
    let what = if artifacts == 1 {
        "an artifact"
    } else {
        "artifacts"
    };
    format!("{tried} ({how_many}for {what})")
}

/// ", 2 failed wishes", nothing without one.
// C: part of insight.c show_conduct
fn failed_wishes_en(failed: u32) -> String {
    match failed {
        0 => String::new(),
        1 => ", 1 failed wish".to_string(),
        n => format!(", {n} failed wishes"),
    }
}
