use super::*;

#[test]
fn number_pad_off_leaves_every_key() {
    assert_eq!(pad_key(0, 'h'), Some('h'));
    assert_eq!(pad_key(0, '4'), Some('4'));
}

// C: cmd.c reset_commands, ndir "47896321"
#[test]
fn digits_walk_and_their_meta_runs() {
    let walk: String = "47896321".chars().filter_map(|d| pad_key(1, d)).collect();
    assert_eq!(walk, "hykulnjb");
    assert_eq!(pad_key(1, meta(b'4')), Some('H'));
    assert_eq!(pad_key(1, '5'), Some('G'));
    assert_eq!(pad_key(1, meta(b'5')), Some('g'));
    assert_eq!(pad_key(1, '0'), None); // "Unknown command '0'."
    assert_eq!(pad_key(1, '.'), Some('.'));
}

// C: cmd.c commands_init, the number_pad bindings
#[test]
fn freed_letters_take_their_commands() {
    assert_eq!(pad_key(1, 'h'), Some('?'));
    assert_eq!(pad_key(1, 'k'), Some('\x04'));
    assert_eq!(pad_key(1, 'j'), Some(meta(b'j')));
    assert_eq!(pad_key(1, '-'), Some('F'));
    assert_eq!(pad_key(1, 'b'), None);
    assert_eq!(pad_key(1, 's'), Some('s'));
    // the rush keys `^H` and `^J` go with the letters they were made of
    assert_eq!(pad_key(1, '\x08'), None);
    assert_eq!(pad_key(1, '\n'), None);
}

#[test]
fn phone_layout_and_the_german_keyboard() {
    assert_eq!(pad_key(3, '1'), Some('y'));
    assert_eq!(pad_key(4, '8'), Some('j'));
    assert_eq!(pad_key(2, meta(b'0')), Some('I'));
    assert_eq!(pad_key(-1, 'z'), Some('y'));
    assert_eq!(pad_key(-1, 'y'), Some('z'));
}

#[test]
fn help_lines_name_the_keys_that_walk() {
    let line = "Use 'h', 'j' or 'H'.";
    assert_eq!(named_keys(1, line, true), "Use '4', '2' or 'M-4'.");
    assert_eq!(named_keys(0, line, true), line);
    assert_eq!(named_keys(-1, "y  k  u", false), "z  k  u");
}
