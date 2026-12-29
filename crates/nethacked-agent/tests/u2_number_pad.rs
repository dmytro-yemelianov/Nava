use nethacked_agent::{AgentSession, Command, PadKey, Reply};

fn padded() -> AgentSession {
    let mut s = AgentSession::new(1).unwrap();
    s.set_option("number_pad:1");
    s
}

// C: cmd.c parse, the count prefix `n`
#[test]
fn n_starts_a_count_and_the_next_digit_walks() {
    let mut s = padded();
    assert_eq!(s.pad_key('n', true), PadKey::Taken);
    assert_eq!(s.pad_key('2', true), PadKey::Key('2'));
    assert_eq!(s.pad_key('.', true), PadKey::Key('.'));
    assert_eq!(s.pad_key('2', true), PadKey::Key('j'));
}

#[test]
fn a_way_is_asked_by_digit_and_s_stays_self() {
    let mut s = padded();
    assert_eq!(s.pad_key('8', false), PadKey::Key('k'));
    assert_eq!(s.pad_key('s', false), PadKey::Key('s'));
    assert_eq!(s.pad_key('b', false), PadKey::Unbound);
}

#[test]
fn whatdoes_and_the_direction_help_name_the_digits() {
    let mut s = padded();
    let help = s.direction_help().join("\n");
    assert!(help.contains("4- . -6"), "{help}");
    for (key, does) in [
        ("5", "rush prefix"),
        // C: cmd.c misc_keys, gc.Cmd.spkeys[NHKF_COUNT]
        ("n", "for digits when preceding a command with a count"),
    ] {
        s.command(Command::Whatdoes, &[]);
        let answer = nethacked_agent::Answer::Text(key.into());
        let Reply::Done { messages, .. } = s.command(Command::Answer, &[answer]) else {
            panic!("not told");
        };
        assert!(messages.iter().any(|m| m.contains(does)), "{messages:?}");
    }
}
