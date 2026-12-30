use nethacked_types::Locale;

use crate::Messages;

/// One line for every `livelog_printf` of the C source (LUASTATS apart), with
/// the names and numbers it puts in.
const SAMPLES: &[&str] = &[
    "Vasyl the lawful female human Samurai entered the dungeon",
    "found Excalibur on the floor",
    "permanently converted to chaotic",
    "used a helm to turn neutral",
    "eschewed atheism, by dropping a long sword on an altar",
    "entered level 2, the Gnomish Mines",
    "became literate by naming Sting",
    "chose a long sword to be named \"Sting\"",
    "obtained her first pet (a little dog)",
    "ate for the first time - newt",
    "consumed animal products (newt) for the first time",
    "tasted meat (newt) for the first time",
    "changed form for the first time by mimicking a pile of gold",
    "ate for the first time (spinach)",
    "consumed animal products for the first time, by eating an egg",
    "tasted meat for the first time, by eating a meatball",
    "tasted meat by-products for the first time, by eating a tripe ration",
    "became literate by reading the fortune inside a cookie",
    "averted death (killed by a newt)",
    "became literate by engraving \"Elbereth\"",
    "lost experience level 3",
    "lost all experience",
    "gained experience level 2",
    "regained experience level 2",
    "was denied Excalibur!  The Lady of the Lake has deemed her unworthy",
    "was given Excalibur by the Lady of the Lake",
    "ate for the first time, by chewing through a boulder",
    "ate for the first time, by chewing through a tree",
    "ate for the first time, by chewing through rock",
    "ate for the first time, by chewing through iron bars",
    "ate for the first time, by chewing through a door",
    "killed for the first time",
    "attained the rank of Rhizotomist (level 3)",
    "acquired the Bell of Opening",
    "became literate by deciphering a scroll label",
    "bribed Asmodeus with 100 zorkmids for safe passage",
    "killed Medusa",
    "Medusa has been killed",
    "murdered Sirius, his faithful dog",
    "just blew up her bag of holding",
    "just blew up her bag of holding via tipping",
    "transformed into a newt",
    "polymorphed into a newt",
    "became experience level 3 as a new newt",
    "changed form for the first time, becoming a newt",
    "polymorphed her first item",
    "was crowned \"The Hand of Elbereth\" by Tyr",
    "became Tyr's Envoy of Balance",
    "was chosen to take lives for the Glory of Tyr",
    "was bestowed with a long sword",
    "had her wielded long sword transformed into Excalibur",
    "was bestowed with Vorpal Blade",
    "was bestowed with Stormbringer",
    "was bestowed with Excalibur by Tyr",
    "rejected atheism by offering a newt corpse on an altar of Tyr",
    "rejected atheism with a prayer",
    "rejected atheism by turning undead",
    "rejected atheism by consulting with the priest of Tyr",
    "Lord Sato has expelled you from the quest",
    "Lord Sato has granted access to proceed deeper into the quest",
    "became literate by reading a fortune cookie",
    "became literate by reading a T-shirt",
    "became literate by reading an apron",
    "became literate by reading a dunce cap",
    "became literate by reading a cornuthaum",
    "became literate by reading a credit card",
    "became literate by reading a magic marker",
    "became literate by reading a coin's engravings",
    "became literate by reading the divine signature of Odin",
    "became literate by reading a candy bar wrapper",
    "became literate by reading a book",
    "became literate by reading a scroll",
    "declined to perform class genocide",
    "performed her first genocide (class o)",
    "genocided class o",
    "declined to perform genocide",
    "performed her first genocide (newts)",
    "genocided newts",
    "stole 100 zorkmids worth of merchandise from Asidonhopo's general store",
    "completed 1st Sokoban level",
    "hit with a wielded weapon (long sword) for the first time",
    "became literate by writing a scroll",
    "polymorphed her first object",
    "declined to make a wish",
    "made her first wish - \"blessed +2 gray dragon scale mail\"",
    "made a wish - \"long sword\"",
    "wish failed for \"long sword\"",
];

/// Names that stay as typed, and what a wish or an engraving quotes.
const NAMES: &[&str] = &["Vasyl", "Sting", "Asmodeus", "Asidonhopo", "Sirius"];

#[test]
fn no_line_of_the_chronicle_stays_in_english() {
    let mut english = Vec::new();
    for line in SAMPLES {
        let uk = Messages::chronicle_line(line, true, Locale::Uk);
        // what stands in quotes was typed
        let bare: String = uk.split('"').step_by(2).collect();
        let latin = bare
            .split(|c: char| !c.is_ascii_alphabetic())
            .any(|word| word.len() > 1 && !NAMES.contains(&word));
        if latin {
            english.push(format!("{line} => {uk}"));
        }
    }
    assert!(english.is_empty(), "{}", english.join("\n"));
}
