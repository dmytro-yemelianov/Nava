//! The choice of a character on the terminal: the engine's questions, one screen each. What is
//! asked and what fits together is the engine's ([`Chooser`]); here are keys and drawing.

use crate::keys::map_ukrainian_key;
use crate::modals::show_page;
use crate::packs::{self, Chosen};
use crate::render::screen_offsets;
use crossterm::{
    cursor::MoveTo,
    event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    queue,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{Clear, ClearType},
};
use nava_agent::datadir::scores_dir;
use nava_agent::{Chooser, ChooserLine, ChooserStep, ChooserView};
use nava_data::ruleset::{Ruleset, RulesetRef};
use nava_i18n::{Locale, Messages};
use std::io::{self, Stdout, Write};
use std::sync::Arc;

/// The rows of a window of the menu under its title and blank line, over its footer.
const PAGE: usize = 20;

/// The line of a menu as C's tty draws it: the letter, `+` for a ticked row, and the text.
fn shown(line: &ChooserLine) -> String {
    match line.key {
        Some(key) => format!("{key} {} {}", if line.on { '+' } else { '-' }, line.text),
        None => line.text.clone(),
    }
}

/// The lines of page `page` of `view`, the prompt first, and the number of pages.
pub(crate) fn window(view: &ChooserView, page: usize, locale: Locale) -> (Vec<String>, usize) {
    let pages = view.lines.len().div_ceil(PAGE).max(1);
    let page = page.min(pages - 1);
    let mut out = vec![view.prompt.clone(), String::new()];
    out.extend(view.lines.iter().skip(page * PAGE).take(PAGE).map(shown));
    if pages > 1 {
        out.push(Messages::inventory_page_footer(page + 1, pages, locale));
    }
    (out, pages)
}

fn draw(stdout: &mut Stdout, lines: &[String]) -> io::Result<()> {
    let (ox, oy) = screen_offsets();
    queue!(stdout, Clear(ClearType::All))?;
    for (y, line) in lines.iter().enumerate() {
        let color = if y == 0 { Color::Yellow } else { Color::White };
        queue!(
            stdout,
            MoveTo(ox + 1, oy + y as u16),
            SetForegroundColor(color),
            Print(line),
            ResetColor
        )?;
    }
    stdout.flush()
}

/// F2 among the chooser's characters: one no question asks for.
const HANDBOOK: char = '\u{f002}';
/// F3 there.
const PACKS: char = '\u{f003}';

/// The character of a key event, as the chooser reads it: Enter is `\n`, Escape `\x1b`.
/// Ctrl+C and Ctrl+D leave, as Escape does.
pub(crate) fn char_of(key: KeyEvent) -> Option<char> {
    let control = key.modifiers.contains(KeyModifiers::CONTROL);
    match key.code {
        KeyCode::Char('c' | 'd') if control => Some('\x1b'),
        KeyCode::Char(c) => Some(map_ukrainian_key(c)),
        KeyCode::Enter => Some('\n'),
        KeyCode::Esc => Some('\x1b'),
        KeyCode::F(2) => Some(HANDBOOK),
        KeyCode::F(3) => Some(PACKS),
        _ => None,
    }
}

/// One key on the menu: `>`, `<` and, before the last page, space turn its pages.
pub(crate) fn turn(page: usize, pages: usize, key: char) -> Option<usize> {
    match key {
        '>' => Some((page + 1).min(pages - 1)),
        '<' => Some(page.saturating_sub(1)),
        ' ' if page + 1 < pages => Some(page + 1),
        _ => None,
    }
}

fn read_char() -> io::Result<char> {
    loop {
        if let Event::Key(key) = crate::input::read_event()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            if let Some(c) = char_of(key) {
                return Ok(c);
            }
        }
    }
}

/// What the fruit's line holds after `key`; `Some` once it is finished, with the name to set.
// C: win/tty/getline.c hooked_tty_getlin: Escape empties a line with text, else it cancels
fn fruit_line(typed: &mut String, key: KeyEvent) -> Option<Option<String>> {
    match (char_of(key), key.code) {
        (Some('\n'), _) => return Some(Some(std::mem::take(typed))),
        (Some('\x1b'), _) if typed.is_empty() => return Some(None),
        (Some('\x1b'), _) => typed.clear(),
        (_, KeyCode::Backspace) => {
            typed.pop();
        }
        // as typed: the name may be Ukrainian
        (_, KeyCode::Char(c)) if !c.is_control() => typed.push(c),
        _ => {}
    }
    None
}

/// Asks the fruit's name; an empty or blank line leaves it as it was.
fn ask_fruit(stdout: &mut Stdout, chooser: &mut Chooser, locale: Locale) -> io::Result<()> {
    let mut typed = String::new();
    loop {
        let prompt = Messages::chooser_fruit_prompt(locale);
        draw(stdout, &[format!("{prompt} {typed}")])?;
        let Event::Key(key) = crate::input::read_event()? else {
            continue;
        };
        if key.kind != KeyEventKind::Press {
            continue;
        }
        if let Some(name) = fruit_line(&mut typed, key) {
            if let Some(name) = name.filter(|n| !n.trim().is_empty()) {
                chooser.set_fruit(&name);
            }
            return Ok(());
        }
    }
}

/// What the start offers beside the character: the explore mode, which `!` turns, and the
/// list of scores, which `#` opens; and the rules of the game, which F3 chooses.
pub(crate) struct StartScreen {
    pub explore: bool,
    pub rules: (Arc<Ruleset>, RulesetRef),
    scores: Vec<String>,
}

impl StartScreen {
    pub fn new(explore: bool, rules: (Arc<Ruleset>, RulesetRef), locale: Locale) -> StartScreen {
        // each pack has scores of its own
        let dir = scores_dir(&crate::saves::data_dir(), &rules.1);
        StartScreen {
            explore,
            rules,
            scores: crate::endgame::score_lines(&dir, locale),
        }
    }

    fn footer(&self, fruit: &str, locale: Locale) -> [String; 6] {
        let rules = packs::name(&self.rules.0, locale);
        [
            String::new(),
            Messages::chooser_fruit(fruit, locale),
            Messages::chooser_explore(self.explore, locale),
            Messages::chooser_scores(locale).into(),
            Messages::chooser_handbook(locale).into(),
            Messages::chooser_packs(rules.as_deref(), locale),
        ]
    }

    /// F3: the rule packs; the one she chooses there is played.
    fn choose_rules(&mut self, stdout: &mut Stdout, locale: Locale) -> io::Result<()> {
        let rules = match packs::open(stdout, locale, None)? {
            None => return Ok(()),
            Some(Chosen::Original) => (Ruleset::vanilla(), RulesetRef::vanilla()),
            Some(Chosen::Pack(path)) => match nava_pack::load_path(&path) {
                Ok(rules) => rules,
                Err(e) => {
                    let why = [format!("{}: {e}", path.display())];
                    return show_page(stdout, &why, Messages::more_label(locale));
                }
            },
        };
        *self = StartScreen::new(self.explore, rules, locale);
        Ok(())
    }

    /// `#`: the list, in windows as long as the screen.
    fn show_scores(&self, stdout: &mut Stdout, locale: Locale) -> io::Result<()> {
        show_page(stdout, &self.scores, Messages::more_label(locale))
    }
}

/// Puts the questions of `chooser` until it is done (true) or left (false).
pub(crate) fn choose(
    stdout: &mut Stdout,
    chooser: &mut Chooser,
    screen: &mut StartScreen,
    locale: Locale,
) -> io::Result<bool> {
    let mut page = 0;
    loop {
        // C `pline`: what the engine said is read before the next window
        let said = chooser.take_messages();
        if !said.is_empty() {
            let more = format!("{}  --More--", said.join("  "));
            draw(stdout, std::slice::from_ref(&more))?;
            read_char()?;
        }
        let Some(view) = chooser.view() else {
            return Ok(chooser.step() == ChooserStep::Done);
        };
        let (mut lines, pages) = window(&view, page, locale);
        lines.extend(screen.footer(&chooser.fruit(), locale));
        draw(stdout, &lines)?;
        let key = read_char()?;
        if key == '%' {
            ask_fruit(stdout, chooser, locale)?;
            continue;
        }
        if key == '!' {
            screen.explore = !screen.explore;
            continue;
        }
        if key == HANDBOOK {
            crate::handbook::open(stdout, "", locale)?;
            continue;
        }
        if key == PACKS {
            screen.choose_rules(stdout, locale)?;
            continue;
        }
        if key == '#' {
            screen.show_scores(stdout, locale)?;
            continue;
        }
        if let Some(to) = turn(page, pages, key) {
            page = to;
            continue;
        }
        let before = view.prompt;
        chooser.key(key);
        if chooser.view().is_some_and(|v| v.prompt != before) {
            page = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chooser(locale: Locale) -> Chooser {
        Chooser::new(7, "Ann", Default::default(), Default::default(), locale)
    }

    /// Every question of the choice is one window with C's letters, in both languages.
    #[test]
    fn the_questions_are_drawn_in_both_languages() {
        for (locale, role) in [(Locale::En, "Pick a role"), (Locale::Uk, "Оберіть")] {
            let mut c = chooser(locale);
            c.key('n');
            let (lines, pages) = window(&c.view().unwrap(), 0, locale);
            assert!(lines[0].starts_with(role), "{lines:?}");
            assert!(lines.iter().any(|l| l.starts_with("w - ")), "{lines:?}");
            assert_eq!(pages, 2, "{lines:?}");
        }
    }

    /// The filter is longer than a screen: its pages turn, and space confirms on the last.
    #[test]
    fn the_filter_turns_its_pages() {
        let mut c = chooser(Locale::En);
        "n~".chars().for_each(|k| {
            c.key(k);
        });
        let view = c.view().unwrap();
        let (_, pages) = window(&view, 0, Locale::En);
        assert_eq!(turn(0, pages, ' '), Some(1));
        assert_eq!(turn(pages - 1, pages, ' '), None);
        assert_eq!(turn(0, pages, '<'), Some(0));
    }

    #[test]
    fn the_fruit_is_typed_in_any_language_and_defaults_to_c_s() {
        let mut c = chooser(Locale::Uk);
        assert_eq!(c.fruit(), "slime mold");
        let mut typed = String::new();
        let press = |code| KeyEvent::new(code, KeyModifiers::NONE);
        for ch in "хурмаx".chars() {
            assert_eq!(fruit_line(&mut typed, press(KeyCode::Char(ch))), None);
        }
        fruit_line(&mut typed, press(KeyCode::Backspace));
        let done = fruit_line(&mut typed, press(KeyCode::Enter));
        assert_eq!(done, Some(Some("хурма".to_string())));
        c.set_fruit("хурма");
        assert_eq!(c.fruit(), "хурма");
        assert_eq!(fruit_line(&mut typed, press(KeyCode::Esc)), Some(None));
    }

    #[test]
    fn control_c_leaves_and_enter_is_a_newline() {
        let key = |code, m| char_of(KeyEvent::new(code, m));
        assert_eq!(key(KeyCode::Char('c'), KeyModifiers::CONTROL), Some('\x1b'));
        assert_eq!(key(KeyCode::Enter, KeyModifiers::NONE), Some('\n'));
        assert_eq!(key(KeyCode::F(1), KeyModifiers::NONE), None);
    }
}
