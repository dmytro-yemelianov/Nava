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

/// C's `makeplural` of the part's name, as the callers give it.
#[test]
fn an_irregular_plural_is_known() {
    use nethacked_i18n::grammar::makeplural;
    for part in [
        "rear hoof",
        "forehoof",
        "claw",
        "rear paw",
        "tarsus",
        "hypha",
    ] {
        let many = makeplural(part);
        let line = Messages::hands_are_occupied(&many, UK);
        assert_ne!(line, "Ваші руки зайняті!", "{many}");
    }
}

/// A form without hands is told so in the words of the hands it lacks.
#[test]
fn no_hands_are_hands_in_every_form() {
    use nethacked_i18n::CannotLoot;
    for part in ["pseudopod", "foreclaw", "hand"] {
        let line = Messages::cannot_loot(CannotLoot::NoHands, part, UK);
        assert_eq!(line, "У вас немає рук!", "{part}");
    }
}

/// The face in the accusative, as the four lines of it need it.
#[test]
fn a_face_of_another_form_is_the_object_of_the_verb() {
    for (face, seen) in [
        ("face", "обличчя"),
        ("front", "передню частину"),
        ("dark spot", "темну пляму"),
        ("light sensitive cell", "світлочутливу клітину"),
    ] {
        let lines = [
            Messages::you_burn_your_face(face, UK),
            Messages::book_radiates(false, face, UK),
            Messages::blood_drips(face, UK),
            Messages::cant_see_your_face("beautiful", face, UK),
        ];
        for line in lines {
            assert!(line.contains(seen), "{face}: {line}");
            println!("{line}");
        }
    }
}

#[test]
fn wounded_legs_and_greasy_fingers_are_hers() {
    use nethacked_i18n::{LegWork, WoundedLeg};
    let hurt = |which, leg| Messages::legs_in_no_shape(which, leg, LegWork::Kicking, UK);
    let left = hurt(WoundedLeg::Left, "rear leg");
    assert!(left.starts_with("Ваша ліва задня нога болить, "), "{left}");
    let both = hurt(WoundedLeg::Both, "lower pseudopod");
    assert!(!both.contains("ноги"), "{both}");
    let greasy = Messages::greasy_meal("deep fried", "foreclaws", false, UK);
    assert!(
        !greasy.contains("пальці") && !greasy.contains("руки"),
        "{greasy}"
    );
    let slips = Messages::slips_from_your("Маркер", false, "claws", UK);
    assert!(slips.contains("пазурів"), "{slips}");
    for line in [left, both, greasy, slips] {
        println!("{line}");
    }
}
