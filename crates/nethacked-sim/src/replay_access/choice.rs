//! The choice of a character before there is a world, and its tape.

use std::collections::VecDeque;

use nethacked_i18n::Locale;

use crate::character_choice::CharacterChoice;
use crate::oracle::{Draw, Tape};

/// What the replay reaches of [`CharacterChoice`].
pub trait ChoiceAccess {
    /// Replays `draws`; a draw that is not C's unwinds with a `TapeMiss`.
    fn attach_soft_tape(&mut self, draws: VecDeque<Draw>);
    /// The draws of the tape not taken, `None` without a tape.
    fn tape_draws(&self) -> Option<&VecDeque<Draw>>;
    fn question_waits(&self) -> bool;
    fn keys_and_rows(&self, locale: Locale) -> Vec<(char, String)>;
    fn menu_lines(&self, locale: Locale) -> Vec<String>;
}

impl ChoiceAccess for CharacterChoice {
    fn attach_soft_tape(&mut self, draws: VecDeque<Draw>) {
        self.tape = Tape::soft(draws);
    }

    fn tape_draws(&self) -> Option<&VecDeque<Draw>> {
        self.tape.draws()
    }

    fn question_waits(&self) -> bool {
        self.question.is_some()
    }

    fn keys_and_rows(&self, locale: Locale) -> Vec<(char, String)> {
        CharacterChoice::keys_and_rows(self, locale)
    }

    fn menu_lines(&self, locale: Locale) -> Vec<String> {
        CharacterChoice::menu_lines(self, locale)
    }
}
