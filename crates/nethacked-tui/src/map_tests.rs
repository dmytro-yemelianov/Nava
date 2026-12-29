//! What the terminal draws of the map: the effects a step draws for a moment and the switch
//! that stops them, the cursor's keys and marks, the remembered dark floor and a statue.

use crate::cursor::cursor_key;
use crate::render::{draw_effects, marked_cell, style_for};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use crossterm::style::{Attribute, Color};
use nethacked_agent::{
    AgentSession, Answer, CellKind, Command, GetposCursor, MarkStyle, PromptKind, Reply,
};
use nethacked_sim::Coord;

fn session(seed: u64, stage: &str) -> AgentSession {
    let mut s = AgentSession::new(seed).unwrap();
    s.set_dev(true);
    s.stage(stage).unwrap();
    s
}

fn here(s: &AgentSession) -> Coord {
    s.player_coord().unwrap()
}

fn key(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)
}

fn direction(c: char) -> Answer {
    let answered = crate::prompts::answer_for_key(&PromptKind::Direction, key(c));
    match answered {
        crate::prompts::PromptStep::Answer(a) => a,
        step => panic!("{step:?}"),
    }
}

/// The bytes the terminal writes for the effects of a wand's bolt at a newt.
fn bolt(less_motion: bool) -> Vec<u8> {
    let stage = r#"{"items":[{"name":"wand of magic missile","spe":5}],
        "monsters":[{"name":"newt","dx":2,"dy":0}]}"#;
    let mut s = session(15, stage);
    s.set_less_motion(less_motion);
    let wand = s.inventory().last().unwrap().letter;
    s.command(Command::Zap, &[Answer::Item(wand), direction('l')]);
    let mut out = Vec::new();
    draw_effects(&mut out, &s.effects(), (0, 0), (80, (0, 22))).unwrap();
    out
}

// C: zap.c dobuzz (tmp_at)
#[test]
fn a_brief_effect_is_drawn_and_less_motion_draws_none() {
    assert!(!bolt(false).is_empty(), "the bolt is drawn");
    assert!(bolt(true).is_empty(), "no effect with --no-motion");
}

#[test]
fn a_statue_that_lies_there_is_its_monsters_letter() {
    let mut s = session(15, r#"{"items":[{"name":"statue"}]}"#);
    let statue = s.inventory().last().unwrap().letter;
    let world = s.world_mut();
    let named = |(_, i): &(_, &nethacked_arena::ItemRecord)| i.name == "statue";
    let id = world.arena.items.iter().find(named).unwrap().0;
    let newt = nethacked_arena::CorpseSpecies::Vanilla(nethacked_data::MonsterSpeciesId::NEWT);
    world.arena.items[id].obj.corpsenm = Some(newt);
    let at = here(&s);
    s.command(Command::Drop, &[Answer::Item(statue)]);
    let step = s.command(Command::Move(nethacked_sim::Direction::West), &[]);
    assert!(matches!(step, Reply::Done { .. }), "{step:?}");
    assert_ne!(here(&s), at, "she stepped off it");
    // her pet may stand on it for a while
    for _ in 0..20 {
        if s.screen().rows[at.y][at.x].kind == CellKind::Monster {
            s.command(Command::Wait, &[]);
        }
    }
    let cell = s.screen().rows[at.y][at.x];
    assert_eq!((cell.ch, cell.kind), (':', CellKind::Object));
}

// C: display.c newsym (S_darkroom), wintty.c (CLR_BLACK shown dark grey)
#[test]
fn the_dark_floor_she_remembers_is_drawn_and_can_be_seen() {
    let mut s = session(15, r#"{"intrinsics":[{"prop":"Blinded","timeout":50}]}"#);
    s.command(Command::Wait, &[]);
    let screen = s.screen();
    let room = |at: Coord| *s.world().level.get_tile(at) == nethacked_types::Tile::Room;
    let mut dark = 0;
    for (y, row) in screen.rows.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            let at = Coord::new_unchecked(x, y);
            if cell.kind != CellKind::Remembered || cell.ch != '.' || !room(at) {
                continue;
            }
            let style = style_for(cell);
            assert_eq!(style.foreground_color, Some(Color::DarkGrey), "{at:?}");
            assert!(style.attributes.has(Attribute::Dim));
            dark += 1;
        }
    }
    assert!(dark > 0, "{}", screen.to_text());
}

// C: getpos.c getpos (NHKF_GETPOS_*)
#[test]
fn the_cursor_keys_step_to_the_monsters_and_back() {
    let stage = r#"{"monsters":[{"name":"newt","dx":3,"dy":0,"sleeping":true}]}"#;
    let mut s = session(15, stage);
    let hero = here(&s);
    let mut keys = GetposCursor::open(&mut s, "getpos:glance", "");
    let mut press = |c: char| keys.key(&mut s, cursor_key(key(c)).unwrap()).at;
    let mut seen = Vec::new();
    for _ in 0..4 {
        seen.push(press('m'));
    }
    let newt = Coord::new_unchecked(hero.x + 3, hero.y);
    assert!(seen.contains(&newt), "{seen:?}");
    assert_eq!(press('@'), hero);
    assert_eq!(press('m'), seen[0], "the list starts over after @");
    assert_eq!(press('M'), hero, "the capital goes back");
    // a key of the cursor stays one
    assert_eq!(press('l'), Coord::new_unchecked(hero.x + 1, hero.y));
}

// C: getpos.c getpos_sethilite, getpos_toggle_hilite_state; apply.c display_jump_positions
#[test]
fn a_jump_marks_the_squares_it_takes() {
    let stage = r#"{"intrinsics":[{"prop":"Jumping","timeout":0}]}"#;
    let mut s = session(15, stage);
    let asked = s.command(Command::Jump, &[]);
    let pending = s.pending_question().is_some() || matches!(asked, Reply::Ask(_));
    assert!(pending, "{asked:?}");
    let mut keys = GetposCursor::open(&mut s, "question:answer", "");
    let (style, marked) = keys.marks();
    let marked = marked.to_vec();
    assert_eq!(style, MarkStyle::Background);
    assert!(!marked.is_empty() && !marked.contains(&here(&s)));
    let screen = s.screen();
    let cell = |at: Coord| screen.rows[at.y][at.x];
    let (drawn, ch) = marked_cell(&cell(marked[0]), marked[0], (style, &marked));
    assert_eq!(drawn.background_color, Some(Color::Blue));
    assert_eq!(ch, cell(marked[0]).ch);
    let at = keys.key(&mut s, 'z').at;
    assert!(marked.contains(&at), "z steps to a square that is taken");
    keys.key(&mut s, '$');
    assert!(keys.marks().1.is_empty(), "hidden");
    keys.key(&mut s, '$');
    let (style, marked) = keys.marks();
    let (_, ch) = marked_cell(&cell(marked[0]), marked[0], (style, marked));
    assert_eq!((style, ch), (MarkStyle::Symbol, '$'));
}

// C: getpos.c getpos, NHKF_GETPOS_HELP, NHKF_ESC and quitchars
#[test]
fn the_terminals_named_keys_reach_the_cursor() {
    let mut s = session(15, "{}");
    let mut keys = GetposCursor::open(&mut s, "getpos:call", "");
    let mut press = |code| {
        let key = cursor_key(KeyEvent::new(code, KeyModifiers::NONE));
        keys.key(&mut s, key.unwrap())
    };
    let at = press(KeyCode::Right).at;
    let help = press(KeyCode::Char('?'));
    assert!(help.page.is_some_and(|page| page.len() > 10) && help.top.is_some());
    assert_eq!((help.at, help.end), (at, None));
    assert_eq!(press(KeyCode::Esc).end, Some(Answer::Cancel));
    assert_eq!(press(KeyCode::Enter).end, Some(Answer::Cancel));
}
