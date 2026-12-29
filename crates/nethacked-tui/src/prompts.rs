//! Key to answer: the pure half of the terminal's prompt handling. No terminal
//! or world access, so it is unit-testable.

use crate::keys::map_ukrainian_key;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use nethacked_agent::{
    direction_for_key, yn_key, Answer, MenuItem, MenuMode, MenuStep, MenuWindow, Prompt, PromptKind,
};
use nethacked_types::LARGEST_INT;

/// The C key a press stands for: Ctrl+letter is `letter & 0x1f`, Alt+letter is
/// `letter | 0x80`, arrows are `hjkl`. The Ukrainian layout is mapped first,
/// so `з` is `p` before the modifiers apply.
// decided: C's `altmeta` reads an Escape and the next key as one with Alt: the terminal
// library and the browser give Alt themselves, the option set or not
pub fn key_char(key: KeyEvent) -> Option<char> {
    let c = match key.code {
        KeyCode::Char(c) => map_ukrainian_key(c),
        KeyCode::Left => return Some('h'),
        KeyCode::Down => return Some('j'),
        KeyCode::Up => return Some('k'),
        KeyCode::Right => return Some('l'),
        _ => return None,
    };
    if !c.is_ascii() {
        return Some(c);
    }
    let mut byte = c as u8;
    // C: cmd.c C('_') is #retravel; the bytes 0x1c-0x1f are no digits.
    if key.modifiers.contains(KeyModifiers::CONTROL)
        && (c.is_ascii_alphabetic() || matches!(c, '\\' | ']' | '^' | '_'))
    {
        byte &= 0x1f;
    }
    if key.modifiers.contains(KeyModifiers::ALT) {
        byte |= 0x80;
    }
    Some(char::from(byte))
}

/// What one key press does inside a prompt.
#[derive(Debug, Clone, PartialEq)]
pub enum PromptStep {
    Answer(Answer),
    /// Draw the `candidates` of an item prompt (`?`).
    ShowCandidates,
    /// Draw all the items of an item prompt (`*`).
    ShowAll,
    /// `:` in a menu: read a line, then give it to `PromptInput::searched`.
    Search,
    Ignore,
}

/// What the user has typed so far into the current prompt: the digits before
/// an item letter (C `getobj`'s count) and the menu window of a menu prompt
/// (its page, its ticks, the count before a letter).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct PromptInput {
    pub count: u32,
    /// Rows per menu page (C `lmax`); 0 means one page for all rows.
    pub per_page: usize,
    window: Option<MenuWindow>,
}

impl PromptInput {
    /// The window of a menu prompt, made on first use and paged for
    /// `per_page` rows; `None` for any other prompt.
    pub fn menu(&mut self, kind: &PromptKind) -> Option<&mut MenuWindow> {
        let PromptKind::Menu { items, mode } = kind else {
            return None;
        };
        let per_page = self.per_page;
        let window = self
            .window
            .get_or_insert_with(|| MenuWindow::new(items.clone(), mode.clone(), per_page));
        window.set_per_page(per_page);
        Some(window)
    }

    /// The line read for [`PromptStep::Search`], `None` for an escape.
    pub fn searched(&mut self, line: Option<&str>) -> PromptStep {
        self.window
            .as_mut()
            .map_or(PromptStep::Ignore, |w| menu_result(w.search(line)))
    }
}

fn menu_result(step: MenuStep) -> PromptStep {
    match step {
        MenuStep::Continue => PromptStep::Ignore,
        MenuStep::Search => PromptStep::Search,
        MenuStep::Done(answer) => PromptStep::Answer(answer),
    }
}

/// The char a key sends to a menu window: Enter and Esc as C reads them, the
/// page keys of the terminal as the paging keys, letters as typed (arrows are
/// no letters here).
fn menu_char(key: KeyEvent) -> Option<char> {
    match key.code {
        KeyCode::Esc => Some('\x1b'),
        KeyCode::Enter => Some('\n'),
        KeyCode::PageDown => Some('>'),
        KeyCode::PageUp => Some('<'),
        KeyCode::Home => Some('^'),
        KeyCode::End => Some('|'),
        KeyCode::Char(_) => key_char(key),
        _ => None,
    }
}

/// The menu that stands for a yes-or-no `prompt` (`query_menu`).
pub(crate) fn yn_as_menu(prompt: &Prompt, items: Vec<MenuItem>) -> Prompt {
    Prompt {
        kind: PromptKind::Menu {
            items,
            mode: MenuMode::One,
        },
        ..prompt.clone()
    }
}

/// The yes-or-no answer a pick of the menu's `rows` is: the picked row's key,
/// the default for none or an escape, `Cancel` without a default.
// C: cmd.c yn_function_menu
pub(crate) fn yn_answer(prompt: &Prompt, rows: &[MenuItem], answer: Answer) -> Answer {
    let picked = match answer {
        Answer::Menu(at) => at.first().and_then(|&i| rows.get(i)?.keys.chars().next()),
        _ => None,
    };
    let default = match &prompt.kind {
        PromptKind::YesNo { default, .. } => *default,
        _ => None,
    };
    picked.or(default).map_or(Answer::Cancel, Answer::YesNo)
}

/// C `getobj`, `getdir`, `yn_function` keys, with no state: a count or a tick
/// is lost. A `Text` prompt is answered by the line editor, not by one key; a
/// `Position` prompt by `cursor.rs`.
#[cfg_attr(not(test), allow(dead_code))]
pub fn answer_for_key(kind: &PromptKind, key: KeyEvent) -> PromptStep {
    answer_for_input(kind, key, &mut PromptInput::default())
}

/// `answer_for_key` with the prompt's typed state. Digits before an item
/// letter send `Answer::ItemCount`; in a pick-any menu a row's key ticks it
/// and Enter sends the ticked rows.
pub fn answer_for_input(kind: &PromptKind, key: KeyEvent, input: &mut PromptInput) -> PromptStep {
    // a menu and a question with choices read an escape themselves
    let own_escape = match kind {
        PromptKind::Menu { .. } => true,
        PromptKind::YesNo { choices, .. } => !choices.is_empty(),
        _ => false,
    };
    if key.code == KeyCode::Esc && !own_escape {
        return PromptStep::Answer(Answer::Cancel);
    }
    let c = key_char(key);
    match kind {
        PromptKind::Item { .. } => item_input_step(key, c, input),
        PromptKind::Direction => direction_step(c),
        // C tty_yn_function (topl.c:400-433): the key is lower-cased unless the
        // allowed set has an upper-case letter. With no choices any key
        // answers and keeps its case (the letter of `#adjust`).
        PromptKind::YesNo { choices, .. } if choices.is_empty() => match (key.code, c) {
            (KeyCode::Enter, _) => PromptStep::Answer(Answer::YesNo('\n')),
            (KeyCode::Char(_), Some(c)) => PromptStep::Answer(Answer::YesNo(c)),
            _ => PromptStep::Ignore,
        },
        PromptKind::YesNo { choices, default } => {
            let c = match key.code {
                KeyCode::Esc => Some('\x1b'),
                KeyCode::Enter => Some('\r'),
                _ => c,
            };
            c.and_then(|c| yn_key(choices, *default, c))
                .map_or(PromptStep::Ignore, PromptStep::Answer)
        }
        PromptKind::Text => PromptStep::Ignore,
        PromptKind::Position => PromptStep::Ignore,
        PromptKind::Menu { .. } => match (input.menu(kind), menu_char(key)) {
            (Some(window), Some(c)) => menu_result(window.key(c)),
            _ => PromptStep::Ignore,
        },
        // A page is drawn by the app (`modals::show_page`); the answer is Cancel.
        PromptKind::Page { .. } => PromptStep::Answer(Answer::Cancel),
    }
}

/// C `getobj`: digits build a count, Backspace takes one off, a letter ends it.
fn item_input_step(key: KeyEvent, c: Option<char>, input: &mut PromptInput) -> PromptStep {
    if key.code == KeyCode::Backspace {
        input.count /= 10;
        return PromptStep::Ignore;
    }
    // C: invent.c getobj (quitchars)
    if key.code == KeyCode::Enter || matches!(c, Some(' ' | '\n' | '\r')) {
        return PromptStep::Answer(Answer::Cancel);
    }
    if let Some(d) = c.and_then(|c| c.to_digit(10)) {
        input.count = (input.count * 10 + d).min(LARGEST_INT);
        return PromptStep::Ignore;
    }
    match item_step(c) {
        // C: invent.c getobj: only HANDS_SYM '-' returns before the count is used.
        PromptStep::Answer(Answer::Item(l)) if input.count > 0 && l != '-' => {
            PromptStep::Answer(Answer::ItemCount(l, input.count))
        }
        step => step,
    }
}

// C: invent.c getobj
fn item_step(c: Option<char>) -> PromptStep {
    match c {
        Some(c) if c.is_ascii_alphabetic() || matches!(c, '-' | '#' | '$') => {
            PromptStep::Answer(Answer::Item(c))
        }
        Some('?') => PromptStep::ShowCandidates,
        Some('*') => PromptStep::ShowAll,
        _ => PromptStep::Ignore,
    }
}

// C: cmd.c getdir (QUITCHARS leave; another key is told it is no direction)
fn direction_step(c: Option<char>) -> PromptStep {
    match c {
        Some(' ') | None => PromptStep::Answer(Answer::Cancel),
        Some(c) => PromptStep::Answer(
            direction_for_key(c).map_or_else(|| Answer::Text(c.into()), Answer::Direction),
        ),
    }
}

#[cfg(test)]
#[path = "prompts_tests.rs"]
mod tests;
