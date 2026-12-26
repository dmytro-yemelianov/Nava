//! The lines of a colour or a liquid that she imagines (C `hcolor`,
//! `hliquid`) stay whole sentences in Ukrainian.

use nethacked_data::display_words::{HCOLORS, HLIQUIDS};
use nethacked_i18n::imagined::Imagined;
use nethacked_i18n::{HandGlow, Locale, Messages};

const UK: Locale = Locale::Uk;

#[test]
fn the_glow_of_her_hands_is_the_colour_she_imagines() {
    for (index, name) in HCOLORS.iter().enumerate() {
        let hue = Imagined::color("red", Some(index));
        for glow in [
            HandGlow::Intensifies,
            HandGlow::Brilliant(false),
            HandGlow::Brilliant(true),
        ] {
            let line = Messages::hands_glow("hands", glow, hue, UK);
            let red = ["Червоне ", "-червоним", " червоним."];
            assert!(!red.iter().any(|w| line.contains(w)), "{name}: {line}");
            println!("{name}: {line}");
        }
    }
}

#[test]
fn frozen_and_molten_liquids_are_in_ukrainian() {
    // one past the list: C's `hliquid` draws the true word
    let names = HLIQUIDS.iter().chain([&"water"]);
    for (index, name) in names.enumerate() {
        let liquid = Imagined::liquid("water", Some(index));
        for line in [
            Messages::seen_ice("thin ice", Some(liquid), UK),
            Messages::back_on_ground(false, false, true, "thin ice", Some(liquid), UK),
            Messages::back_on_ground(true, true, true, "ice", Some(liquid), UK),
            Messages::find_yourself_on_lava(Imagined::liquid("molten lava", Some(index)), UK),
        ] {
            assert!(
                !line.contains("frozen") && !line.contains("льод"),
                "{name}: {line}"
            );
            println!("{name}: {line}");
        }
    }
}
