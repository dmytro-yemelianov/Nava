//! The page of enlightenment: its frame, and `^X`.

use nethacked_data::role_tables::{role_stats, RoleStats};
use nethacked_i18n::grammar::{an, makeplural};
use nethacked_i18n::imagined::{drawn_god_uk, Case};
use nethacked_i18n::{
    capitalize_first, counted, elapsed_time, enlightenment_word, phrase, role_choice::role_title,
};
use nethacked_types::{Alignment, Locale};

use super::Enlightenment;
use crate::end::EndHow;
use crate::events::GameEvent;
use crate::world::SimulationWorld;

/// C `final`: `ENL_GAMEINPROGRESS`, `ENL_GAMEOVERALIVE`, `ENL_GAMEOVERDEAD`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Final {
    InProgress,
    OverAlive,
    OverDead,
}

impl Final {
    /// How a game that ended by `how` is told of.
    // C: end.c disclose
    pub fn of(how: EndHow) -> Self {
        match how >= EndHow::Panicked {
            true => Final::OverAlive,
            false => Final::OverDead,
        }
    }

    /// C's truth of `final`.
    pub fn over(self) -> bool {
        self != Final::InProgress
    }
}

/// C `mode` and `final`, which every section reads.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Mode {
    /// `mode & BASICENLIGHTENMENT`.
    pub basic: bool,
    /// `mode & MAGICENLIGHTENMENT`.
    pub magic: bool,
    pub fin: Final,
}

/// C `align_str(alignment)`.
// C: insight.c align_str
pub fn align_str(alignment: Alignment) -> &'static str {
    match alignment {
        Alignment::Chaotic => "chaotic",
        Alignment::Neutral => "neutral",
        Alignment::Lawful => "lawful",
        Alignment::Unaligned => "unaligned",
    }
}

impl SimulationWorld {
    /// `^X`: more is shown, as if at the end, in debug and explore mode.
    // C: insight.c doattributes
    pub(super) fn doattributes(&mut self, events: &mut Vec<GameEvent>) {
        let magic = self.wizard() || self.discover();
        let page = self.enlightenment(true, magic, Final::InProgress, events);
        events.push(page);
    }

    /// What a potion, a wand, a fountain or an artifact shows her of herself.
    // C: insight.c enlightenment(MAGICENLIGHTENMENT, ENL_GAMEINPROGRESS)
    pub(crate) fn magic_enlightenment(&mut self, events: &mut Vec<GameEvent>) {
        let page = self.enlightenment(false, true, Final::InProgress, events);
        events.push(page);
    }

    /// The page. To build it draws on the game's stream where C does (a
    /// hallucinating hero's money, whether she can pray), so it is built once
    /// for each time C shows it.
    // C: insight.c enlightenment
    pub fn enlightenment(
        &mut self,
        basic: bool,
        magic: bool,
        fin: Final,
        events: &mut Vec<GameEvent>,
    ) -> GameEvent {
        let mode = Mode { basic, magic, fin };
        let mut en = Enlightenment::in_locale(fin.over(), self.locale);
        let name = capitalize_first(&self.arena.actors[self.player_id].name);
        let mut role = self.enl_role(self.innate_female());
        if self.locale == Locale::Uk {
            role = role.to_lowercase();
        }
        en.plain(phrase!("%s the %s's attributes:", name, role));
        let title = en.lines.remove(0);
        if basic {
            self.background_enlightenment(mode, &mut en);
            self.basics_enlightenment(mode, &mut en);
            self.characteristics_enlightenment(mode, &mut en);
        }
        self.status_enlightenment(mode, &mut en);
        if magic {
            self.attributes_enlightenment(mode, &mut en, events);
        }
        self.miscellaneous_enlightenment(mode, &mut en);
        let lines = en.lines;
        GameEvent::Page { title, lines }
    }

    // C: part of insight.c enlightenment
    fn miscellaneous_enlightenment(&self, mode: Mode, en: &mut Enlightenment) {
        en.out("");
        en.plain("Miscellaneous:");
        let (wizard, over) = (self.wizard(), mode.fin.over());
        if mode.basic && (wizard || self.discover() || over) {
            if wizard {
                en.you_are("running in debug mode", "");
            } else if self.discover() {
                en.you_are("running in explore mode", "");
            }
            let numbones = i64::from(self.progress.history.roleplay.numbones);
            if !self.options.bones {
                // not saving bones is told of only where she just died
                en.you_have_x(match mode.fin {
                    Final::OverDead => "disabled loading and storing of bones levels",
                    _ => "disabled loading of bones levels",
                });
            } else if numbones == 0 {
                let (now, then) = ("haven't encountered", "didn't encounter");
                en.msg("You ", now, then, " any bones levels", "");
            } else {
                let levels = counted(numbones, "bones level", false, self.locale);
                en.you_have_x(phrase!("encountered %s", levels));
            }
        }
        let time = self.progress.history.urealtime;
        let time = match over {
            true => time,
            false => time.settled(self.clock.now),
        };
        let time = elapsed_time(time.realtime, self.locale);
        en.msg(
            "Total elapsed playing time ",
            "is",
            "was",
            phrase!("%s", time),
            "",
        );
    }

    /// Whether she was a woman before she took this form, if she took one.
    pub(crate) fn innate_female(&self) -> bool {
        match self.hero.upolyd() {
            true => self.hero.mfemale,
            false => self.hero_female(),
        }
    }

    /// C `gu.urole`.
    pub(super) fn enl_role_stats(&self) -> Option<&'static RoleStats> {
        role_stats(self.role_name())
    }

    /// The name of her role as a woman or a man, in her language.
    pub(super) fn enl_role(&self, female: bool) -> String {
        let of_women = self.enl_role_stats().and_then(|r| r.name_female);
        let name = of_women.filter(|_| female).unwrap_or(self.role_name());
        role_title(name, self.locale)
    }

    /// A word of the page in her language.
    pub(crate) fn enl_word<'a>(&self, en: &'a str) -> &'a str {
        enlightenment_word(en, self.locale)
    }

    /// C `align_gname` in a line of this page: Ukrainian has its own name,
    /// in the case of the line.
    pub(super) fn enl_god(&self, align: Alignment, case: Case) -> String {
        let god = self.align_gname(Some(align));
        match self.locale {
            Locale::En => god,
            Locale::Uk => drawn_god_uk(&god, case),
        }
    }

    /// C `an(name)`; Ukrainian has no article.
    pub(super) fn enl_an(&self, name: &str) -> String {
        match self.locale {
            Locale::En => an(name),
            Locale::Uk => name.to_string(),
        }
    }

    /// C `makeplural(name)` of an English word.
    pub(super) fn enl_plural(&self, name: &str) -> String {
        let plural = makeplural(name);
        self.enl_word(&plural).to_string()
    }
}
