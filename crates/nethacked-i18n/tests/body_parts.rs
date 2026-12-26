//! The Ukrainian lines that name a part of her body, in the words of her form
//! (C polyself.c `mbodypart`).

use nethacked_i18n::{Locale, Messages};

const UK: Locale = Locale::Uk;

#[test]
fn a_fingertip_is_named_once() {
    for (part, name) in [
        ("fingertip", "ваш кінчик пальця"),
        ("claw tip", "ваш кінчик пазура"),
        ("hoof tip", "ваш кінчик копита"),
        ("setae", "ваші щетинки"),
    ] {
        assert_eq!(Messages::your_fingertip(part, UK), name, "{part}");
    }
}

#[test]
fn a_line_of_the_feet_takes_the_part_of_her_form() {
    let at = |feet| Messages::at_your_feet(Some("Книга"), false, feet, UK);
    assert!(at("feet").contains("ваших ніг"), "{}", at("feet"));
    assert!(
        at("rear paws").contains("ваших задніх лап"),
        "{}",
        at("rear paws")
    );
}
