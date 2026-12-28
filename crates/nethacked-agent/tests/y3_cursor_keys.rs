//! What each key of the cursor does (C getpos.c getpos).

use nethacked_agent::{AgentSession, Answer, Command, GetposCursor, PromptKind, Reply};
use nethacked_core::ast::PickKey;
use nethacked_types::{Coord, Locale};

fn session(stage: &str) -> AgentSession {
    let mut s = AgentSession::new(15).unwrap();
    s.set_locale(Locale::En).unwrap();
    s.set_dev(true);
    s.stage(stage).unwrap();
    s
}

/// The cursor of the question that `cmd` asks.
fn cursor(s: &mut AgentSession, cmd: Command) -> GetposCursor {
    let Reply::Ask(p) = s.command(cmd, &[]) else {
        let q = s.pending_question().expect("a square is asked for");
        return GetposCursor::open(s, "question:answer", &q.text);
    };
    GetposCursor::open(s, &p.id, &p.text)
}

fn top(step: nethacked_agent::CursorStep) -> String {
    step.top.unwrap_or_default().join("  ")
}

const NEWT: &str = r#"{"monsters":[{"name":"newt","dx":3,"dy":0,"sleeping":true}]}"#;

#[test]
fn the_settings_are_told_and_last_as_options() {
    let mut s = session(NEWT);
    let mut c = cursor(&mut s, Command::Travel);
    for line in [
        "Limiting targets to those in sight.",
        "Limiting targets to those in same area.",
        "Not limiting targets.",
        "Limiting targets to those in sight.",
    ] {
        assert_eq!(top(c.key(&mut s, '"')), line);
        assert!(s.messages().last().unwrap().contains(line));
    }
    let menu = "Using a menu to show possible targets for 'm|M', 'o|O', 'd|D', and 'x|X'.";
    assert_eq!(top(c.key(&mut s, '!')), menu);
    let skip = "Skipping over similar terrain when fastmoving the cursor.";
    assert_eq!(top(c.key(&mut s, '*')), skip);
    let off = top(c.key(&mut s, '#'));
    let goal = "Move cursor to the desired destination:";
    let line = "Automatic description of features under cursor is off.";
    assert_eq!(off, format!("{line}  {goal}"));
    assert_eq!(c.key(&mut s, 'l').top, None, "no description now");
    // the next question has them, and the next game
    assert!(c.key(&mut s, '\x1b').end == Some(Answer::Cancel));
    let options = &s.world().options;
    assert!(options.getpos.menu && options.getpos.moveskip && !options.getpos.autodescribe);
    assert_eq!(options.getpos.filter, 'v');
    let mut kept = nethacked_agent::KeptOptions::default();
    assert!(kept.note(s.world(), s.drawn()));
    let kept = kept.text();
    assert!(
        kept.contains("whatis_filter") && kept.contains("whatis_menu"),
        "{kept}"
    );
}

#[test]
fn a_menu_of_the_pairs_moves_the_cursor_and_escape_does_not() {
    let mut s = session(NEWT);
    let hero = s.world().hero_coord();
    let mut c = cursor(&mut s, Command::Travel);
    c.key(&mut s, '!');
    let menu = c.key(&mut s, 'm').menu.expect("a menu");
    assert_eq!(menu.text, "Pick a monster for travel destination");
    assert_eq!(c.menu_picked(&mut s, &Answer::Cancel).at, hero);
    c.key(&mut s, 'm');
    let PromptKind::Menu { items, .. } = menu.kind else {
        panic!()
    };
    assert_eq!(items[0].keys, "a", "a letter picks the row");
    let row = items.iter().position(|r| r.text.contains("newt"));
    let step = c.menu_picked(&mut s, &Answer::Menu(vec![row.unwrap()]));
    assert_eq!(step.at, Coord::new_unchecked(hero.x + 3, hero.y));
    assert!(top(step).contains("newt"));
    c.key(&mut s, '!');
    assert!(c.key(&mut s, 'm').menu.is_none(), "the list again");
}

#[test]
fn a_prefix_makes_the_next_way_fast() {
    let mut s = session("{}");
    let hero = s.world().hero_coord();
    let mut c = cursor(&mut s, Command::Travel);
    let to = |dx: usize| Coord::new_unchecked((hero.x + dx).min(79), hero.y);
    for prefix in ['G', 'g'] {
        c.point(hero);
        assert_eq!(c.key(&mut s, prefix).at, hero);
        assert_eq!(c.key(&mut s, 'l').at, to(8));
        assert_eq!(c.key(&mut s, 'l').at, to(9), "one key only");
    }
    c.point(hero);
    assert_eq!(c.key(&mut s, 'L').at, to(8));
}

#[test]
fn help_shows_a_window_and_the_question_again() {
    let mut s = session("{}");
    let mut c = cursor(&mut s, Command::Glance);
    let step = c.key(&mut s, '?');
    let page = step.page.clone().unwrap().join("\n");
    assert!(
        page.contains("Type a '.' or ',' or ';' or ':' when"),
        "{page}"
    );
    let goal = "Move cursor to a monster, object or location:";
    assert_eq!(top(step), goal);
    assert_eq!(top(c.key(&mut s, '\x12')), goal);
}

#[test]
fn a_symbol_is_found_and_a_stray_key_is_answered() {
    let mut s = session(r#"{"terrain":[{"kind":"fountain","dx":2,"dy":0}]}"#);
    let hero = s.world().hero_coord();
    let mut c = cursor(&mut s, Command::Travel);
    let step = c.key(&mut s, '{');
    assert_eq!(step.at, Coord::new_unchecked(hero.x + 2, hero.y));
    assert!(top(step).contains("fountain"));
    let line = "Can't find dungeon feature '_'.";
    assert_eq!(top(c.key(&mut s, '_')), line);
    let step = c.key(&mut s, 'q');
    assert_eq!(step.end, None, "travel asks by force");
    let line = "Unknown direction: 'q' (use 'h', 'j', 'k', 'l' or '.').";
    assert_eq!(top(step), line);
    assert_eq!(c.key(&mut s, ' ').end, None);
}

#[test]
fn a_question_without_force_is_over_at_a_stray_key() {
    for (key, line) in [
        ('q', "Unknown direction: 'q' (aborted).  Done."),
        (' ', "Done."),
    ] {
        let mut s = session("{}");
        s.set_option("autodescribe");
        let mut c = GetposCursor::open(&mut s, "getpos:call", "");
        let end = c.key(&mut s, key).end;
        assert_eq!(end, Some(Answer::Cancel));
        // the line is said before those of the command
        let Reply::Done { messages, .. } = s.command(Command::Look, &[]) else {
            panic!()
        };
        assert_eq!(messages.join("  ").find(line), Some(0), "{messages:?}");
    }
}

#[test]
fn the_four_keys_pick_each_in_its_way() {
    let mut s = session("{}");
    let hero = s.world().hero_coord();
    for (key, answer) in [
        ('.', Answer::Position(hero)),
        (',', Answer::Pick(hero, PickKey::Quick)),
        (';', Answer::Pick(hero, PickKey::Once)),
        (':', Answer::Pick(hero, PickKey::Verbose)),
    ] {
        let mut c = GetposCursor::open(&mut s, "getpos:travel", "");
        assert_eq!(c.key(&mut s, key).end, Some(answer.clone()));
        // `_` takes any of them
        let reply = s.command(Command::Travel, &[answer]);
        assert!(matches!(reply, Reply::Done { .. }), "{key}: {reply:?}");
    }
}

#[test]
fn the_cursor_draws_nothing_and_costs_no_time() {
    let mut s = session(NEWT);
    let before = s.world().clone();
    let mut c = cursor(&mut s, Command::Travel);
    for key in "?mM\"oO!mdx*LJg{#zGhaA@^<_q$\x12 ".chars() {
        c.key(&mut s, key);
    }
    let after = s.world().clone();
    assert_eq!(after.scheduler.turn, before.scheduler.turn);
    let draws = |mut w: nethacked_sim::SimulationWorld| w.rn2(1 << 30);
    assert_eq!(draws(after), draws(before));
}
