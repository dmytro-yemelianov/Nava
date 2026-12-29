//! The tables of the options, the menus and the help (M8b U1).

use nethacked_data::achievements::VANQ_ORDERS;
use nethacked_data::option_defaults as d;
use nethacked_i18n::words::{help_text, Words};
use nethacked_i18n::{Messages, StuckIn};
use nethacked_types::Locale;

const TABLES: [Words; 8] = [
    Words::OptionName,
    Words::OptionDescription,
    Words::OptionValue,
    Words::ObjectMenu,
    Words::SquareMenu,
    Words::HelpHeading,
    Words::Setter,
    Words::StatusField,
];

#[test]
fn every_option_has_a_name_and_a_description() {
    for o in d::OPTION_INFO {
        assert!(Words::OptionName.uk(o.name).is_some(), "{}", o.name);
        if !o.description.is_empty() {
            let found = Words::OptionDescription.uk(o.description);
            assert!(found.is_some(), "{}", o.description);
        }
        assert!(Words::OptionValue.uk(o.section).is_some(), "{}", o.section);
    }
}

#[test]
fn every_value_of_an_option_has_its_words() {
    let paranoia = d::PARANOIA.iter().flat_map(|p| [p.name, p.help]);
    let orders = VANQ_ORDERS.iter().flat_map(|row| [row.1, row.2]);
    let lists = [d::UNLOCK_TYPES, d::BURDEN_TYPES, d::SORTLOOT_TYPES];
    let words = lists.into_iter().flatten().copied();
    for word in paranoia.chain(orders).chain(words) {
        assert!(
            word.is_empty() || Words::OptionValue.uk(word).is_some(),
            "{word}"
        );
    }
}

#[test]
fn a_row_keeps_the_places_of_its_names_and_has_one_key() {
    for table in TABLES {
        let mut seen = std::collections::HashSet::new();
        for (en, uk) in table.rows() {
            assert!(seen.insert(en), "twice: {en}");
            assert!(!uk.is_empty(), "{en}");
            assert_eq!(en.matches("%s").count(), uk.matches("%s").count(), "{en}");
        }
    }
}

#[test]
fn a_format_takes_its_names_in_order() {
    let row = "Do what with %s?";
    let en = Words::ObjectMenu.fill(row, &["the apple"], Locale::En);
    assert_eq!(en, "Do what with the apple?");
    let uk = Words::ObjectMenu.fill(row, &["яблуко"], Locale::Uk);
    assert_eq!(uk, "Що зробити з предметом: яблуко?");
    assert_eq!(
        Words::SquareMenu.say("no such row", Locale::Uk),
        "no such row"
    );
}

#[test]
fn the_help_texts_are_in_both_languages() {
    for file in ["help", "hh", "opthelp", "optmenu"] {
        let en = help_text(file, Locale::En).unwrap();
        let uk = help_text(file, Locale::Uk).unwrap();
        assert_ne!(en, uk, "{file}");
    }
    assert_eq!(help_text("license", Locale::Uk), None);
    let opthelp = help_text("opthelp", Locale::Uk).unwrap();
    for o in d::OPTION_INFO {
        assert!(opthelp.contains(o.name), "{}", o.name);
    }
}

// C: pager.c look_at_object. The place stands beside the name, whatever its gender.
#[test]
fn what_hangs_in_a_tree_is_told_by_its_place() {
    let hung = |dangling| StuckIn::Tree { dangling }.after_name(Locale::Uk);
    assert_eq!(hung(true), " (на гілці дерева)");
    assert_eq!(hung(false), " (у гілках дерева)");
}

// C: shk.c says
#[test]
fn one_who_speaks_signs_to_a_deaf_hero() {
    assert_eq!(Messages::says(true, Locale::En), "signs");
    assert_eq!(Messages::says(false, Locale::En), "says");
    assert_ne!(
        Messages::says(true, Locale::Uk),
        Messages::says(false, Locale::Uk)
    );
}
