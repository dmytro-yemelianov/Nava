//! The cursor's help fits the screen in both languages.

use nethacked_i18n::{GetposHelp as Line, Gfilter, Gloc};
use nethacked_types::Locale;

// C: getpos.c getpos_help_keyxhelp, which shortens its widest line for 80 columns
#[test]
fn every_pair_of_keys_fits_eighty_columns() {
    let keys = ('x', 'X');
    let glocs = [
        Gloc::Mons,
        Gloc::Objs,
        Gloc::Door,
        Gloc::Explore,
        Gloc::Interesting,
    ];
    for gloc in glocs {
        for filter in [Gfilter::None, Gfilter::View, Gfilter::Area] {
            for menu in [false, true] {
                let line = Line::Pair {
                    keys,
                    gloc,
                    filter,
                    menu,
                };
                for locale in [Locale::En, Locale::Uk] {
                    let text = line.text(locale);
                    assert!(text.chars().count() < 80, "{text}");
                }
            }
        }
    }
}
