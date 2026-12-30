//! Seats with a staged scene, and short forms of the calls.

use nethacked_agent::{AgentSession, InventoryRow};
use nethacked_data::{CharacterConfig, RoleId};
use nethacked_mcp::{Outcome, Seat, Turn};

/// A Valkyrie in the first room, with `stage` set up (none: empty).
pub fn seat(stage: &str) -> Seat {
    let config = CharacterConfig {
        role: RoleId::Valkyrie,
        ..CharacterConfig::default()
    };
    let mut session = AgentSession::new_with_character(10, config).unwrap();
    session.set_dev(true);
    if !stage.is_empty() {
        session.stage(stage).unwrap();
    }
    Seat::new("g", session)
}

pub fn run(seat: &mut Seat, name: &str) -> Turn {
    seat.command(name, None, false, &[])
}

pub fn texts(answers: &[&str]) -> Vec<Option<String>> {
    answers.iter().map(|a| Some(a.to_string())).collect()
}

pub fn answer(seat: &mut Seat, text: &str) -> Turn {
    seat.answer(&texts(&[text]))
}

pub fn row(seat: &Seat, name: &str) -> InventoryRow {
    let rows = seat.inventory();
    let found = rows.iter().find(|r| !r.heading && r.text.contains(name));
    found
        .unwrap_or_else(|| panic!("no {name} in {rows:?}"))
        .clone()
}

pub fn letter(seat: &Seat, name: &str) -> String {
    row(seat, name).letter.unwrap()
}

pub fn asked(turn: &Turn) -> &str {
    assert_eq!(turn.outcome, Outcome::Ask, "{turn:?}");
    &turn.ask.as_ref().expect("a question").text
}

pub fn said(turn: &Turn) -> String {
    turn.messages.join("  ")
}

pub fn save(seat: &mut Seat) -> Vec<u8> {
    seat.session_mut().save_bytes()
}
