//! What C asks the hero of the debug mode, and the way into the explore mode.
use crate::equipment::wear_word_uk;
use crate::{t_monster, Messages};
use nethacked_types::Locale;

/// A question or a line of C's debug and explore modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebugLine {
    /// C `fountain.c dryup`.
    DryUpFountain,
    /// C `sit.c throne_sit_effect`: which of the thirteen effects.
    ThroneEffect,
    /// C `sit.c throne_sit_effect`: whether the throne goes.
    AnalyzeThrone,
    /// C `pray.c bestow_artifact`.
    GiftArtifact,
    /// C `pray.c dopray`.
    ForceGods,
    /// C `steed.c doride`.
    ForceMount,
    /// C `steed.c mount_steed`.
    HealLegs,
    /// C `weapon.c enhance_weapon_skill`.
    AdvanceFreely,
    /// C `teleport.c scrolltele`.
    Override,
    /// C `end.c done`.
    Die,
    /// C `end.c done`: `true` she choked.
    DontDie(bool),
    /// C `cmd.c enter_explore_mode`.
    AlreadyExploring,
    /// C `cmd.c enter_explore_mode`; `true` from the debug mode.
    ExploreBeware(bool),
    /// C `cmd.c enter_explore_mode`.
    EnterExplore,
    /// C `cmd.c enter_explore_mode`.
    NowExploring,
    /// C `cmd.c enter_explore_mode`; `true` with the debug mode.
    Continuing(bool),
    /// C `read.c create_particular`: `true` from the second try.
    CreateWhat(bool),
    /// C `read.c create_particular`, after an empty line.
    CreateAgain,
    /// C `unixmain.c wd_message`.
    NonScoring,
    /// C `unixmain.c main`, after a restore in the explore or debug mode.
    KeepSaveFile,
}

impl DebugLine {
    pub fn text(self, locale: Locale) -> &'static str {
        let (en, uk) = self.words();
        match locale {
            Locale::En => en,
            Locale::Uk => uk,
        }
    }

    fn words(self) -> (&'static str, &'static str) {
        match self {
            Self::DryUpFountain => ("Dry up fountain?", "Висушити фонтан?"),
            Self::ThroneEffect => (
                "Throne sit effect (1..13) [0=random]",
                "Дія трону (1..13) [0=випадкова]",
            ),
            Self::AnalyzeThrone => ("Analyze throne?", "Проаналізувати трон?"),
            Self::GiftArtifact => ("Gift an artifact?", "Подарувати артефакт?"),
            Self::ForceGods => (
                "Force the gods to be pleased?",
                "Змусити богів бути вдоволеними?",
            ),
            Self::ForceMount => (
                "Force the mount to succeed?",
                "Змусити верхову тварину скоритися?",
            ),
            // C asks the timeout for the sides, which are not in it: never "legs"
            Self::HealLegs => ("Heal your leg?", "Зцілити вашу ногу?"),
            Self::AdvanceFreely => (
                "Advance skills without practice?",
                "Підвищувати вміння без практики?",
            ),
            Self::Override => ("Override?", "Скасувати заборону?"),
            Self::Die => ("Die?", "Померти?"),
            Self::DontDie(false) => ("OK, so you don't die.", "Гаразд, ви не помираєте."),
            Self::DontDie(true) => ("OK, so you don't choke.", "Гаразд, ви не вдавилися."),
            Self::AlreadyExploring => (
                "You are already in explore mode.",
                "Ви вже в режимі дослідження.",
            ),
            Self::ExploreBeware(false) => (
                "Beware!  From explore mode there will be no return to normal game,",
                "Стережіться!  З режиму дослідження немає вороття до звичайної гри,",
            ),
            Self::ExploreBeware(true) => (
                "Beware!  From explore mode there will be no return to debug mode,",
                "Стережіться!  З режиму дослідження немає вороття до режиму налагодження,",
            ),
            Self::EnterExplore => (
                "Do you want to enter explore mode?",
                "Перейти в режим дослідження?",
            ),
            Self::NowExploring => (
                "You are now in non-scoring explore mode.",
                "Тепер ви в режимі дослідження, без рахунку.",
            ),
            Self::Continuing(debug) => continuing(debug),
            Self::CreateWhat(again) => create_what(again),
            Self::CreateAgain => CREATE_AGAIN,
            Self::NonScoring => (
                "You are in non-scoring explore/discovery mode.",
                "Ви в режимі дослідження, без рахунку.",
            ),
            Self::KeepSaveFile => (
                "Do you want to keep the save file?",
                "Залишити файл збереження?",
            ),
        }
    }
}

/// C `cmd.c enter_explore_mode`, when she stays as she is.
fn continuing(debug: bool) -> (&'static str, &'static str) {
    match debug {
        false => ("Continuing with normal game.", "Звичайна гра триває."),
        true => ("Continuing with debug mode.", "Режим налагодження триває."),
    }
}

/// C `read.c create_particular`'s prompt.
fn create_what(again: bool) -> (&'static str, &'static str) {
    match again {
        false => ("Create what kind of monster?", "Яке чудовисько створити?"),
        true => (
            "Create what kind of monster? [type name or symbol]",
            "Яке чудовисько створити? [введіть назву або символ]",
        ),
    }
}

/// C `read.c create_particular`, after an empty line.
const CREATE_AGAIN: (&str, &str) = (
    "Try again (type * for random, ESC to cancel).",
    "Спробуйте ще раз (* — будь-яке, ESC — скасувати).",
);

impl Messages {
    /// C `read.c create_particular_creation`; the names are C's.
    pub fn force_kind(instead: &str, named: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("Creating {instead} instead; force {named}?"),
            Locale::Uk => {
                let (instead, named) = (t_monster(instead, locale), t_monster(named, locale));
                format!("Натомість буде створено: {instead}; усе ж створити: {named}?")
            }
        }
    }

    /// C `unixmain.c wd_message`'s lines for a debug mode that was asked for in vain, where
    /// `sysconf` names nobody who may have it.
    pub fn no_debug_mode(locale: Locale) -> [&'static str; 2] {
        match locale {
            Locale::En => [
                "You cannot access debug (wizard) mode.",
                "Entering explore/discovery mode instead.",
            ],
            Locale::Uk => [
                "Режим налагодження (чарівника) вам недоступний.",
                "Натомість починається режим дослідження.",
            ],
        }
    }

    /// C `do_wear.c better_not_take_that_off`; `corpse` is the monster's name.
    pub fn gloves_off_despite(gloves: &str, corpse: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("Take off your {gloves} despite carrying a dead {corpse}?"),
            Locale::Uk => {
                let gloves = wear_word_uk(gloves);
                format!(
                    "Зняти {gloves}, хоча ви несете мертве тіло ({corpse})?",
                    gloves = crate::acc(gloves)
                )
            }
        }
    }
}
