//! What each key does to each kind of prompt.

use super::*;
use nethacked_sim::Direction;

fn k(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)
}
fn code(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}
fn item() -> PromptKind {
    PromptKind::Item {
        verb: "zap".into(),
        candidates: Vec::new(),
        all: Vec::new(),
    }
}
fn answer(a: Answer) -> PromptStep {
    PromptStep::Answer(a)
}

#[test]
fn esc_cancels_every_kind() {
    let kinds = [
        item(),
        PromptKind::Direction,
        PromptKind::Text,
        PromptKind::Position,
        PromptKind::Menu {
            items: Vec::new(),
            mode: nethacked_agent::MenuMode::One,
        },
    ];
    for kind in &kinds {
        assert_eq!(
            answer_for_key(kind, code(KeyCode::Esc)),
            answer(Answer::Cancel)
        );
    }
}

#[test]
fn item_prompt_keys() {
    assert_eq!(answer_for_key(&item(), k('c')), answer(Answer::Item('c')));
    assert_eq!(answer_for_key(&item(), k('-')), answer(Answer::Item('-')));
    assert_eq!(answer_for_key(&item(), k('?')), PromptStep::ShowCandidates);
    assert_eq!(answer_for_key(&item(), k('*')), PromptStep::ShowAll);
    assert_eq!(answer_for_key(&item(), k('5')), PromptStep::Ignore);
}

#[test]
fn direction_prompt_keys() {
    let d = PromptKind::Direction;
    let dir = |x| answer(Answer::Direction(x));
    assert_eq!(answer_for_key(&d, k('l')), dir(Direction::East));
    assert_eq!(
        answer_for_key(&d, code(KeyCode::Right)),
        dir(Direction::East)
    );
    assert_eq!(answer_for_key(&d, k('y')), dir(Direction::NorthWest));
    assert_eq!(answer_for_key(&d, k('.')), dir(Direction::None));
    assert_eq!(answer_for_key(&d, k('s')), dir(Direction::None));
    assert_eq!(answer_for_key(&d, k('<')), dir(Direction::Up));
    assert_eq!(answer_for_key(&d, k('>')), dir(Direction::Down));
    // the app shows C's help for it and asks again
    assert_eq!(answer_for_key(&d, k('?')), answer(Answer::Text("?".into())));
    assert_eq!(answer_for_key(&d, k('x')), answer(Answer::Text("x".into())));
    assert_eq!(answer_for_key(&d, k(' ')), answer(Answer::Cancel));
    assert_eq!(
        answer_for_key(&d, code(KeyCode::Enter)),
        answer(Answer::Cancel)
    );
}

#[test]
fn yes_no_takes_only_its_choices() {
    let yn = PromptKind::yes_no("yn", None);
    assert_eq!(answer_for_key(&yn, k('y')), answer(Answer::YesNo('y')));
    assert_eq!(answer_for_key(&yn, k('x')), PromptStep::Ignore);
}

#[test]
fn control_and_meta_keys() {
    let with = |c, m| KeyEvent::new(KeyCode::Char(c), m);
    assert_eq!(key_char(with('p', KeyModifiers::CONTROL)), Some('\x10'));
    assert_eq!(key_char(with('p', KeyModifiers::ALT)), Some('\u{f0}'));
    assert_eq!(key_char(with('з', KeyModifiers::ALT)), Some('\u{f0}'));
    assert_eq!(key_char(code(KeyCode::Up)), Some('k'));
    assert_eq!(key_char(code(KeyCode::Enter)), None);
}

#[test]
fn control_punctuation_keeps_its_control_byte() {
    // C: cmd.c C('_') is #retravel; none of 0x1c-0x1f is a digit.
    let ctrl = |c| KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL);
    for (c, byte) in [('\\', '\x1c'), (']', '\x1d'), ('^', '\x1e'), ('_', '\x1f')] {
        assert_eq!(key_char(ctrl(c)), Some(byte));
    }
}

#[test]
fn item_prompt_takes_the_hash_letter() {
    assert_eq!(item_step(Some('#')), answer(Answer::Item('#')));
    assert_eq!(item_step(Some('$')), answer(Answer::Item('$')));
}

#[test]
fn dot_and_s_answer_self() {
    let own = answer(Answer::Direction(Direction::None));
    assert_eq!(direction_step(Some('.')), own);
    assert_eq!(direction_step(Some('s')), own);
}

#[test]
fn direction_keys_come_from_the_generated_table() {
    for (key, dir) in nethacked_data::commands::DIRECTION_KEYS {
        assert_eq!(direction_step(Some(*key)), answer(Answer::Direction(*dir)));
    }
}

fn input_step(kind: &PromptKind, keys: &[KeyEvent], input: &mut PromptInput) -> PromptStep {
    keys.iter()
        .map(|key| answer_for_input(kind, *key, input))
        .last()
        .unwrap()
}

#[test]
fn digits_before_an_item_letter_send_the_count() {
    let mut input = PromptInput::default();
    let keys = [k('1'), k('2'), k('d')];
    assert_eq!(
        input_step(&item(), &keys, &mut input),
        answer(Answer::ItemCount('d', 12))
    );
}

#[test]
fn backspace_takes_a_digit_off_the_count() {
    let mut input = PromptInput::default();
    let keys = [k('1'), k('2'), code(KeyCode::Backspace), k('d')];
    assert_eq!(
        input_step(&item(), &keys, &mut input),
        answer(Answer::ItemCount('d', 1))
    );
}

#[test]
fn a_count_before_the_overflow_letter_is_kept() {
    // C: invent.c getobj reads the count for any letter; only '-' returns before it is used.
    let mut input = PromptInput::default();
    assert_eq!(
        input_step(&item(), &[k('2'), k('#')], &mut input),
        answer(Answer::ItemCount('#', 2))
    );
    let mut input = PromptInput::default();
    assert_eq!(
        input_step(&item(), &[k('2'), k('-')], &mut input),
        answer(Answer::Item('-'))
    );
}

#[test]
fn no_digits_is_a_plain_item_and_zero_is_no_count() {
    let mut input = PromptInput::default();
    assert_eq!(
        input_step(&item(), &[k('d')], &mut input),
        answer(Answer::Item('d'))
    );
    let mut input = PromptInput::default();
    assert_eq!(
        input_step(&item(), &[k('0'), k('d')], &mut input),
        answer(Answer::Item('d'))
    );
}

#[test]
fn a_count_is_capped_like_c() {
    let mut input = PromptInput::default();
    let keys = [k('9'), k('9'), k('9'), k('9'), k('9'), k('9'), k('a')];
    assert_eq!(
        input_step(&item(), &keys, &mut input),
        answer(Answer::ItemCount('a', 32767))
    );
}

#[test]
fn yes_no_lowercases_unless_the_choices_have_capitals() {
    let rl = PromptKind::yes_no("rl", None);
    assert_eq!(answer_for_key(&rl, k('R')), answer(Answer::YesNo('r')));
    assert_eq!(answer_for_key(&rl, k('L')), answer(Answer::YesNo('l')));
    let caps = PromptKind::yes_no("yNa", None);
    assert_eq!(answer_for_key(&caps, k('N')), answer(Answer::YesNo('N')));
    assert_eq!(answer_for_key(&caps, k('n')), PromptStep::Ignore);
}

#[test]
fn yes_no_with_no_choices_takes_any_key_and_keeps_its_case() {
    let any = PromptKind::yes_no("", None);
    assert_eq!(answer_for_key(&any, k('Z')), answer(Answer::YesNo('Z')));
    assert_eq!(answer_for_key(&any, k('j')), answer(Answer::YesNo('j')));
    assert_eq!(answer_for_key(&any, k('?')), answer(Answer::YesNo('?')));
    assert_eq!(
        answer_for_key(&any, code(KeyCode::Esc)),
        answer(Answer::Cancel)
    );
    assert_eq!(
        answer_for_key(&any, code(KeyCode::F(1))),
        PromptStep::Ignore
    );
}

fn menu(items: Vec<nethacked_agent::MenuItem>, mode: nethacked_agent::MenuMode) -> PromptKind {
    PromptKind::Menu { items, mode }
}

fn auto_rows(n: usize) -> Vec<nethacked_agent::MenuItem> {
    (0..n)
        .map(|i| nethacked_agent::MenuItem {
            text: format!("row {i}"),
            keys: "a".into(),
            auto: true,
            ..Default::default()
        })
        .collect()
}

#[test]
fn a_menu_answers_with_counts_and_tells_escape_from_closing() {
    let kind = menu(auto_rows(3), nethacked_agent::MenuMode::Any);
    let mut input = PromptInput::default();
    let keys = [k('2'), k('b'), k('c'), code(KeyCode::Enter)];
    assert_eq!(
        input_step(&kind, &keys, &mut input),
        answer(Answer::MenuCounts(vec![(1, 2), (2, 0)]))
    );
    let mut input = PromptInput::default();
    assert_eq!(
        input_step(&kind, &[code(KeyCode::Enter)], &mut input),
        answer(Answer::Menu(vec![]))
    );
    let mut input = PromptInput::default();
    assert_eq!(
        input_step(&kind, &[code(KeyCode::Esc)], &mut input),
        answer(Answer::Cancel)
    );
}

#[test]
fn a_menu_with_no_pick_closes_on_any_key() {
    let kind = menu(auto_rows(2), nethacked_agent::MenuMode::None);
    for key in [k('x'), k('a'), code(KeyCode::Enter), k(' ')] {
        let mut input = PromptInput::default();
        assert_eq!(
            answer_for_input(&kind, key, &mut input),
            answer(Answer::Cancel)
        );
    }
}

#[test]
fn a_colon_asks_for_a_line_and_the_line_ticks_the_rows() {
    let kind = menu(auto_rows(3), nethacked_agent::MenuMode::Any);
    let mut input = PromptInput::default();
    assert_eq!(
        answer_for_input(&kind, k(':'), &mut input),
        PromptStep::Search
    );
    assert_eq!(input.searched(Some("ROW 2")), PromptStep::Ignore);
    assert_eq!(
        input_step(&kind, &[code(KeyCode::Enter)], &mut input),
        answer(Answer::Menu(vec![2]))
    );
}

#[test]
fn the_page_keys_of_the_terminal_turn_menu_pages() {
    let kind = menu(auto_rows(5), nethacked_agent::MenuMode::Any);
    let mut input = PromptInput {
        per_page: 2,
        ..PromptInput::default()
    };
    input_step(
        &kind,
        &[code(KeyCode::PageDown), code(KeyCode::PageDown)],
        &mut input,
    );
    assert_eq!(input.menu(&kind).unwrap().page(), 2);
    input_step(&kind, &[code(KeyCode::Home)], &mut input);
    assert_eq!(input.menu(&kind).unwrap().page(), 0);
    input_step(&kind, &[code(KeyCode::End)], &mut input);
    assert_eq!(input.menu(&kind).unwrap().page(), 2);
}
#[test]
fn a_yes_or_no_menu_answers_with_the_rows_key_or_the_default() {
    let prompt = Prompt {
        id: "question:answer".into(),
        text: "Really?".into(),
        kind: PromptKind::yes_no("yn", Some('n')),
    };
    let row = |key: &str| MenuItem {
        keys: key.into(),
        ..MenuItem::default()
    };
    let rows = [row("y"), row("n")];
    assert!(matches!(
        yn_as_menu(&prompt, rows.to_vec()).kind,
        PromptKind::Menu { .. }
    ));
    let answers = [Answer::Menu(vec![0]), Answer::Menu(vec![]), Answer::Cancel];
    let said = answers.map(|a| yn_answer(&prompt, &rows, a));
    assert_eq!(said, ['y', 'n', 'n'].map(Answer::YesNo));
}

// C: topl.c tty_yn_function: the space, Enter and escape of a question
#[test]
fn space_enter_and_escape_answer_a_yes_or_no_as_c_does() {
    let said = |kind: &PromptKind, key: KeyCode| answer_for_key(kind, code(key));
    let quit = PromptKind::yes_no("ynq", Some('n'));
    let plain = PromptKind::yes_no("yn", Some('y'));
    let sides = PromptKind::yes_no("rl", None);
    assert_eq!(said(&quit, KeyCode::Char(' ')), answer(Answer::YesNo('n')));
    assert_eq!(said(&plain, KeyCode::Enter), answer(Answer::YesNo('y')));
    assert_eq!(said(&quit, KeyCode::Esc), answer(Answer::YesNo('q')));
    assert_eq!(said(&plain, KeyCode::Esc), answer(Answer::YesNo('n')));
    assert_eq!(said(&sides, KeyCode::Esc), answer(Answer::Cancel));
    assert_eq!(said(&sides, KeyCode::Char(' ')), answer(Answer::Cancel));
}
