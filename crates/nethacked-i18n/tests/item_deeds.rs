//! The rows of the menu of an object that say what it is used for, in Ukrainian.

use nethacked_i18n::{ItemDeed, Locale, Messages};

fn uk(deed: ItemDeed) -> String {
    deed.text(Locale::Uk)
}

// C: invent.c itemactions
#[test]
fn what_is_shot_is_the_means_and_what_is_thrown_the_object() {
    let throw = |shoots, many, coins| {
        uk(ItemDeed::Throw {
            shoots,
            many,
            coins,
            same: false,
        })
    };
    assert_eq!(throw(true, false, false), "Вистрілити цією річчю");
    assert_eq!(throw(true, true, false), "Вистрілити одним із них");
    assert_eq!(throw(false, false, false), "Метнути цю річ");
    let launcher = Some("лук".to_string());
    let fire = ItemDeed::Fire {
        launcher,
        many: true,
    };
    assert_eq!(uk(fire), "Вистрілити одним із них (у руках: лук)");
}

#[test]
fn a_surface_to_write_on_is_named_in_the_nominative() {
    let write = ItemDeed::Engrave {
        carves: false,
        surface: "floor",
        many: false,
    };
    assert_eq!(uk(write), "Написати цим: поверхня — підлога");
}

// C: potion.c dip_ok, dip_hands_ok; invent.c getobj
#[test]
fn a_dip_into_a_potion_says_into_what() {
    let one = Messages::dip_into_word("зілля води", false, Locale::Uk);
    assert_eq!(one, "занурити в це (зілля води)");
    let many = Messages::dip_into_word("зілля води", true, Locale::Uk);
    assert_eq!(many, "занурити в одне з цих (зілля води)");
    let what = Messages::dip_what_into("зілля води", Locale::Uk);
    assert_eq!(what, "взяти, щоб занурити туди (зілля води)");
}
