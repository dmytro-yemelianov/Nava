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

/// The caller gives the word of one hand or leg; the line speaks of both.
#[test]
fn a_line_of_both_takes_the_plural() {
    assert_eq!(
        Messages::hands_are_occupied("claw", UK),
        "Ваші пазурі зайняті!"
    );
    assert_eq!(
        Messages::hands_stop_glowing("claw", true, None, UK),
        "Ваші пазурі більше не поколює."
    );
    assert_eq!(
        Messages::hands_are_occupied("hand", UK),
        "Ваші руки зайняті!"
    );
    let strain = Messages::strain_legs("rear leg", false, UK);
    assert_eq!(strain, "Ви напружуєте задні ноги, та підлога не пускає.");
}
