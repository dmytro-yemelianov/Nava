//! GR43-1, GR43-15: under `number_pad` the ways of the cursor of a square go by
//! the bindings, and every other key is read as typed.

use nethacked_agent::{AgentSession, CursorStep, GetposCursor};

fn at_pad(pad: &str) -> (AgentSession, GetposCursor) {
    let mut s = AgentSession::new(1).unwrap();
    assert!(s.set_option(pad).accepted, "{pad}");
    let c = GetposCursor::open(&mut s, "getpos:far", "");
    (s, c)
}

fn said(step: &CursorStep) -> String {
    step.top.clone().unwrap_or_default().join(" ")
}

// C: getpos.c getpos, movecmd and "Unknown direction"
#[test]
fn a_letter_that_is_no_way_is_read_as_typed() {
    let (mut s, mut c) = at_pad("number_pad:1");
    let start = c.at();
    for key in ['h', 'k', 'y', 'H'] {
        let step = c.key(&mut s, key);
        assert_eq!((step.at, &step.page), (start, &None), "{key}");
        let line = format!("Unknown direction: '{key}' (use '4', '2', '8', '6' or '.').");
        assert_eq!(said(&step), line);
    }
    assert!(c.key(&mut s, '?').page.is_some(), "the help");
}

#[test]
fn digits_their_prefix_and_the_arrows_move() {
    let (mut s, mut c) = at_pad("number_pad:1");
    s.world_mut().options.getpos.moveskip = false;
    let x = c.at().x;
    let east = |c: &GetposCursor| c.at().x as i64 - x as i64;
    assert_eq!(c.key(&mut s, '6').at.x, x + 1);
    c.key(&mut s, '4');
    assert_eq!(east(&c), 0);
    c.key(&mut s, '5');
    c.key(&mut s, '6');
    assert_eq!(east(&c), 8, "a fast step");
    c.press(&mut s, 'h', false);
    assert_eq!(east(&c), 7, "an arrow is what it says");
}

#[test]
fn swapped_keys_leave_y_no_way() {
    let (mut s, mut c) = at_pad("number_pad:-1");
    let start = c.at();
    let step = c.key(&mut s, 'y');
    assert_eq!(step.at, start);
    assert!(
        said(&step).starts_with("Unknown direction: 'y'"),
        "{step:?}"
    );
    let to = c.key(&mut s, 'z').at;
    assert_eq!((to.x, to.y), (start.x - 1, start.y - 1));
}
