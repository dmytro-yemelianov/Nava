//! The hero's name as a client gives it: one line that `xlogfile`, the record and the names
//! of the files can hold.

use nethacked_agent::parse_character;

fn named(name: &str) -> String {
    let c = parse_character(1, Some(name), Some("valkyrie"), None, None, None);
    c.unwrap().name
}

// C: hacklib.c mungspaces, role.c plnamesuffix, global.h PL_NSIZ
#[test]
fn a_given_name_is_one_short_line() {
    for (given, kept) in [
        ("Ann", "Ann"),
        ("  Ann \t of\u{a0} Rivia ", "Ann of Rivia"),
        ("Ann\npoints=9", "Ann"),
        (
            "Ann\tpoints=9\tdeath=ascended",
            "Ann points=9 death=ascended",
        ),
        ("Ann\r\u{1b}[2J\u{0}\u{85}\u{2028}x", "Ann [2J x"),
        ("Ann,Bo", "Ann Bo"),
        ("Ann-Marie", "Ann-Marie"),
        ("Їжак", "Їжак"),
    ] {
        assert_eq!(named(given), kept, "{given:?}");
    }
    assert_eq!(named(&"A".repeat(5000)), "A".repeat(31));
    assert_eq!(named(&"Ї".repeat(300)), "Ї".repeat(31));
    // a blank at the cut is not the name's end
    assert_eq!(
        named(&format!("{} b", "a".repeat(30))),
        "a".repeat(30),
        "cut at a blank"
    );
}

#[test]
fn a_name_of_nothing_leaves_the_default() {
    let c = parse_character(1, None, Some("valkyrie"), None, None, None);
    let default = c.unwrap().name;
    assert!(!default.is_empty());
    for given in ["", "   ", "\t", "\nAnn", ","] {
        assert_eq!(named(given), default, "{given:?}");
    }
}
