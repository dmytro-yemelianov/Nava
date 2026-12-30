//! The shops of C `shtypes[]` (shknam.c) in Ukrainian, and the keeper's name bare
//! of the English possessive.

/// Name or annotation, then the nominative, genitive and locative.
const SHOPS: &[(&str, [&str; 3])] = &[
    (
        "untended shop",
        [
            "крамниця без нагляду",
            "крамниці без нагляду",
            "крамниці без нагляду",
        ],
    ),
    (
        "general store",
        [
            "крамниця всякої всячини",
            "крамниці всякої всячини",
            "крамниці всякої всячини",
        ],
    ),
    (
        "used armor dealership",
        [
            "крамниця вживаних обладунків",
            "крамниці вживаних обладунків",
            "крамниці вживаних обладунків",
        ],
    ),
    (
        "armor shop",
        [
            "крамниця обладунків",
            "крамниці обладунків",
            "крамниці обладунків",
        ],
    ),
    (
        "second-hand bookstore",
        [
            "букіністична крамниця",
            "букіністичної крамниці",
            "букіністичній крамниці",
        ],
    ),
    (
        "scroll shop",
        ["крамниця сувоїв", "крамниці сувоїв", "крамниці сувоїв"],
    ),
    (
        "liquor emporium",
        ["крамниця напоїв", "крамниці напоїв", "крамниці напоїв"],
    ),
    (
        "potion shop",
        ["крамниця зілля", "крамниці зілля", "крамниці зілля"],
    ),
    (
        "antique weapons outlet",
        [
            "крамниця старовинної зброї",
            "крамниці старовинної зброї",
            "крамниці старовинної зброї",
        ],
    ),
    (
        "weapon shop",
        ["крамниця зброї", "крамниці зброї", "крамниці зброї"],
    ),
    (
        "delicatessen",
        [
            "крамниця делікатесів",
            "крамниці делікатесів",
            "крамниці делікатесів",
        ],
    ),
    (
        "food shop",
        ["крамниця їжі", "крамниці їжі", "крамниці їжі"],
    ),
    (
        "jewelers",
        [
            "ювелірна крамниця",
            "ювелірної крамниці",
            "ювелірній крамниці",
        ],
    ),
    (
        "ring shop",
        ["крамниця перснів", "крамниці перснів", "крамниці перснів"],
    ),
    (
        "quality apparel and accessories",
        [
            "крамниця добірного вбрання та прикрас",
            "крамниці добірного вбрання та прикрас",
            "крамниці добірного вбрання та прикрас",
        ],
    ),
    (
        "wand shop",
        ["крамниця жезлів", "крамниці жезлів", "крамниці жезлів"],
    ),
    (
        "hardware store",
        [
            "крамниця господарських товарів",
            "крамниці господарських товарів",
            "крамниці господарських товарів",
        ],
    ),
    (
        "tool shop",
        ["крамниця знарядь", "крамниці знарядь", "крамниці знарядь"],
    ),
    (
        "rare books",
        [
            "крамниця рідкісних книг",
            "крамниці рідкісних книг",
            "крамниці рідкісних книг",
        ],
    ),
    ("bookstore", ["книгарня", "книгарні", "книгарні"]),
    (
        "health food store",
        [
            "крамниця здорової їжі",
            "крамниці здорової їжі",
            "крамниці здорової їжі",
        ],
    ),
    (
        "vegetarian food shop",
        [
            "крамниця вегетаріанської їжі",
            "крамниці вегетаріанської їжі",
            "крамниці вегетаріанської їжі",
        ],
    ),
    (
        "lighting store",
        [
            "крамниця світильників",
            "крамниці світильників",
            "крамниці світильників",
        ],
    ),
    (
        "lighting shop",
        [
            "крамниця світильників",
            "крамниці світильників",
            "крамниці світильників",
        ],
    ),
];

fn forms(shop: &str) -> [&str; 3] {
    let row = SHOPS.iter().find(|(en, _)| *en == shop);
    row.map_or([shop; 3], |(_, uk)| *uk)
}

pub(crate) fn shop_nom(shop: &str) -> &str {
    forms(shop)[0]
}

pub(crate) fn shop_of(shop: &str) -> &str {
    forms(shop)[1]
}

pub(crate) fn shop_in(shop: &str) -> &str {
    forms(shop)[2]
}

/// The keeper's name, which is not declined, without C's `s_suffix`.
pub(crate) fn bare(shks: &str) -> &str {
    let cut = shks.strip_suffix("'s").or_else(|| shks.strip_suffix('\''));
    cut.unwrap_or(shks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shop_has_a_genitive_and_a_locative() {
        for (en, _) in SHOPS {
            assert!(
                shop_of(en).ends_with("крамниці") || shop_of(en) != *en,
                "{en}"
            );
            for form in [shop_nom(en), shop_of(en), shop_in(en)] {
                assert!(
                    !form.chars().any(|c| c.is_ascii_alphabetic()),
                    "{en}: {form}"
                );
            }
        }
        assert_eq!(bare("Izchak's"), "Izchak");
        assert_eq!(bare("Gas'"), "Gas");
    }

    #[test]
    fn every_shop_of_c_is_translated() {
        for shop in nethacked_data::shop_tables::SHTYPES {
            for en in [Some(shop.name), shop.annotation].into_iter().flatten() {
                assert!(SHOPS.iter().any(|row| row.0 == en), "{en}");
            }
        }
    }
}
