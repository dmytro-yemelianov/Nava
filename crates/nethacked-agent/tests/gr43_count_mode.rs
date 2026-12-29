//! GR43-12: the count that `n` begins under `number_pad` ends with the command,
//! the line or the click that follows it, typed or not.

use nethacked_agent::{AgentSession, Command, PadKey};
use nethacked_sim::Coord;

fn after_n(end: impl FnOnce(&mut AgentSession)) -> PadKey {
    let mut s = AgentSession::new(1).unwrap();
    assert!(s.set_option("number_pad:1").accepted);
    assert_eq!(s.pad_key('n', true), PadKey::Taken);
    assert_eq!(s.pad_key('5', true), PadKey::Key('5'), "a count");
    end(&mut s);
    s.pad_key('4', true)
}

// C: cmd.c parse, get_count
#[test]
fn what_is_no_typed_key_ends_the_count() {
    let walk = PadKey::Key('h');
    assert_eq!(after_n(|s| drop(s.command(Command::Wait, &[]))), walk);
    assert_eq!(after_n(|s| s.record_command(&Command::Wait, &[])), walk);
    assert_eq!(after_n(|s| drop(s.space_key())), walk);
    let at = Coord::new_unchecked(1, 1);
    assert_eq!(after_n(|s| drop(s.click_command(at))), walk);
    assert_eq!(after_n(|s| s.end_count_mode()), walk);
}

#[test]
fn a_digit_of_the_count_keeps_it() {
    let still = after_n(|s| drop(s.command(Command::Count(5), &[])));
    assert_eq!(still, PadKey::Key('4'));
}
