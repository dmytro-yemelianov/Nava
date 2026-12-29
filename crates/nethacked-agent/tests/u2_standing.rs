use nethacked_agent::{AgentSession, Command, Reply};

fn standing() -> AgentSession {
    let mut s = AgentSession::new(1).unwrap();
    s.set_option("perm_invent");
    s.set_option("perminv_mode:all");
    s
}

// C: wintty.c selector_to_slot, a letter has its own place
#[test]
fn each_letter_stands_in_its_place_without_its_article() {
    let window = standing().standing().expect("no window");
    assert_eq!(window.side, Some(26));
    assert_eq!(window.slots.len(), 52);
    assert!(window.slots[0].starts_with("a - "), "{:?}", window.slots);
    assert!(!window.slots[0].starts_with("a - a "), "{:?}", window.slots);
}

// C: invent.c doperminv
#[test]
fn perminv_says_it_is_off_and_scrolls_when_on() {
    let mut s = AgentSession::new(1).unwrap();
    let Reply::Done { messages, .. } = s.command(Command::Perminv, &[]) else {
        panic!("asked");
    };
    assert!(
        messages[0].contains("not presently enabled"),
        "{messages:?}"
    );
    let mut s = standing();
    s.command(Command::Perminv, &[]);
    assert_eq!(s.standing().expect("no window").page, 1);
}

#[test]
fn a_refused_window_turns_the_option_off() {
    let mut s = standing();
    let lines = s.refuse_standing("52x81, or 24x129", "24x80");
    assert!(lines[1].ends_with("yours is 24x80."), "{lines:?}");
    assert_eq!(s.standing(), None);
}
