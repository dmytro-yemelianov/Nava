//! M8b X1: the setter of the options, the options of the start, the exceptions of autopickup
//! and the packed texts.

use nethacked_data::texts;
use nethacked_sim::options::{NewGameOptions, PARANOID_PRAY, PARANOID_SWIM, PARANOID_TRAP};
use nethacked_sim::world::{SimulationWorld, Stream};
use nethacked_sim::{Ruleset, RulesetRef};

fn world() -> SimulationWorld {
    SimulationWorld::new_with_seed(7)
}

fn said(w: &mut SimulationWorld, text: &str) -> (bool, Vec<String>) {
    let out = w.set_option(text);
    (out.accepted, out.messages)
}

// C: options.c initoptions_init
#[test]
fn a_new_game_starts_with_c_s_values() {
    let w = world();
    for (name, value) in [
        ("autounlock", "apply-key"),
        ("packorder", "$\")[%?+!=/(*`0_"),
        ("paranoid_confirmation", "pray trap swim"),
        ("pickup_burden", "stressed"),
        ("pickup_types", "all"),
        ("pile_limit", "5"),
        ("sortloot", "loot"),
        ("sortvanquished", "t"),
        ("fruit", "slime mold"),
        ("autopickup", "false"),
        ("pickup_thrown", "true"),
        ("blind", "false"),
    ] {
        assert_eq!(w.option_value(name).as_deref(), Some(value), "{name}");
    }
    let bits = PARANOID_PRAY | PARANOID_SWIM | PARANOID_TRAP;
    assert_eq!(w.options.paranoid_confirmation, bits);
}

// C: options.c parseoptions, optfn_boolean
#[test]
fn a_boolean_is_set_by_each_spelling() {
    let mut w = world();
    let on = |w: &mut SimulationWorld, text: &str| {
        assert!(w.set_option(text).accepted, "{text}");
        w.options.autopickup
    };
    assert!(on(&mut w, "autopickup"));
    assert!(!on(&mut w, "!autopickup"));
    assert!(on(&mut w, "autopickup:yes"));
    assert!(!on(&mut w, "noautopickup"));
    assert!(on(&mut w, "!noautopickup"));
    assert!(!on(&mut w, "autopickup=off"));
    assert_eq!(
        said(&mut w, "verbose"),
        (true, vec!["'verbose' option toggled on.".into()])
    );
    assert_eq!(
        said(&mut w, "!verbose:on"),
        (
            false,
            vec!["Negated boolean 'verbose' should not have a parameter.".into()]
        )
    );
    assert_eq!(
        said(&mut w, "tips:maybe"),
        (
            false,
            vec!["'tips:maybe' is not valid for a boolean.".into()]
        )
    );
    assert_eq!(
        said(&mut w, "splendour"),
        (false, vec!["Unknown option 'splendour'.".into()])
    );
}

// C: options.c optfn_pickup_types, optfn_pile_limit, change_inv_order, optfn_autounlock
#[test]
fn a_compound_takes_its_value_or_says_why_not() {
    let mut w = world();
    assert!(w.set_option("pickup_types:$\"?").accepted);
    assert_eq!(w.options.pickup_types, "$\"?");
    assert_eq!(
        said(&mut w, "pickup_types:$q"),
        (false, vec!["Unknown pickup_types parameter ''.".into()])
    );
    assert!(w.set_option("packorder:%!").accepted);
    assert_eq!(w.options.packorder, "$%!\")[?+=/(*`0_");
    assert_eq!(
        said(&mut w, "packorder:??"),
        (false, vec!["Duplicate object class '?'.".into()])
    );
    assert!(w.set_option("autounlock:untrap+kick").accepted);
    assert_eq!(
        w.option_value("autounlock").as_deref(),
        Some("untrap + kick")
    );
    assert_eq!(
        said(&mut w, "autounlock:none kick"),
        (
            false,
            vec!["Invalid value combination for \"autounlock\": 'none' with some.".into()]
        )
    );
    assert!(w.set_option("!autounlock").accepted && w.options.autounlock == 0);
    assert!(w.set_option("!pile_limit").accepted && w.options.pile_limit == 0);
    assert_eq!(
        said(&mut w, "pile_limit"),
        (true, vec!["Missing parameter for 'pile_limit'.".into()])
    );
    assert_eq!(w.options.pile_limit, 5);
    assert_eq!(
        said(&mut w, "pickup_burden:x"),
        (false, vec!["Unknown pickup_burden parameter 'x'.".into()])
    );
    assert_eq!(
        said(&mut w, "!sortloot:full").1,
        vec!["The sortloot option may not both have a value and be negated.".to_string()]
    );
    assert_eq!(
        said(&mut w, "fruit:mango"),
        (true, vec!["Fruit is now \"mango\".".into()])
    );
    assert_eq!(w.option_value("fruit").as_deref(), Some("mango"));
}

// C: options.c optfn_paranoid_confirmation
#[test]
fn the_paranoid_list_replaces_adds_and_takes_away() {
    let mut w = world();
    let list = |w: &mut SimulationWorld, text: &str| {
        assert!(w.set_option(text).accepted, "{text}");
        w.option_value("paranoid_confirmation").unwrap()
    };
    assert_eq!(list(&mut w, "paranoid_confirmation:quit die"), "quit die");
    assert_eq!(
        list(&mut w, "paranoid_confirmation:+hit !die"),
        "quit attack"
    );
    assert_eq!(list(&mut w, "paranoid_confirmation:-attack"), "quit");
    assert_eq!(list(&mut w, "prayconfirm"), "quit pray");
    assert_eq!(list(&mut w, "!paranoid_confirmation"), "none");
    assert_eq!(
        said(&mut w, "paranoid_confirmation:pray zz"),
        (
            false,
            vec!["Unknown paranoid_confirmation parameter 'zz'.".into()]
        )
    );
    assert_eq!(w.options.paranoid_confirmation, PARANOID_PRAY, "kept");
}

// C: options.c optfn_boolean (set_in_config), petname_optfn (set_gameview)
#[test]
fn the_options_of_the_start_are_taken_only_there_and_saved() {
    let mut start = NewGameOptions::default();
    let out = start.set("pauper,dogname:Rex,!legacy,fruit:kumquat,autopickup");
    assert!(out.accepted && out.messages.is_empty(), "{out:?}");
    assert!(start.roleplay.pauper && start.roleplay.nudist);
    let config = nethacked_data::CharacterConfig {
        name: "Ann".into(),
        role: nethacked_data::RoleId::Valkyrie,
        race: nethacked_data::RaceId::Human,
        gender: nethacked_data::Gender::Female,
        alignment: nethacked_types::Alignment::Neutral,
        pettype: nethacked_data::PetType::None,
        fruit: String::new(),
    };
    let mut stream = Stream::from(7);
    stream.start = start;
    let (ruleset, of) = (Ruleset::vanilla(), RulesetRef::vanilla());
    let mut w = SimulationWorld::new_with_character_and_ruleset(stream, config, ruleset, of);
    let chosen = &w.progress.history.roleplay;
    assert!(chosen.pauper && chosen.nudist, "no kit ends the nudism");
    assert_eq!(w.options.dogname, "Rex");
    assert_eq!(w.option_value("fruit").as_deref(), Some("kumquat"));
    for text in ["blind", "!pauper", "legacy", "dogname:Fido"] {
        assert_eq!(said(&mut w, text), (false, Vec::new()), "{text}");
    }
    assert!(w.add_exception("\"<corpse$\"").accepted);
    let saved = serde_json::to_string(&w).unwrap();
    let back: SimulationWorld = serde_json::from_str(&saved).unwrap();
    assert_eq!(back.options, w.options);
    assert!(back.progress.history.roleplay.pauper);
}

// C: options.c add_autopickup_exception, remove_autopickup_exception
#[test]
fn an_exception_is_read_in_c_s_three_spellings() {
    let mut w = world();
    for mapping in ["\"<lizard\"", "\">corpse$\"", "\"loadstone\" # a comment"] {
        assert!(w.add_exception(mapping).accepted, "{mapping}");
    }
    let list: Vec<_> = w.options.autopickup_exceptions.clone();
    let shown: Vec<_> = list.iter().map(|e| (e.pattern.as_str(), e.grab)).collect();
    assert_eq!(
        shown,
        [("loadstone", false), ("corpse$", false), ("lizard", true)]
    );
    assert!(list[1].matches("newt corpse") && !list[1].matches("corpse stew"));
    let bad = w.add_exception("loadstone");
    assert_eq!(bad.messages, ["syntax error in AUTOPICKUP_EXCEPTION."]);
    let bad = w.add_exception("\"(\"");
    assert!(!bad.accepted);
    assert!(bad.messages[0].starts_with("regex error in AUTOPICKUP_EXCEPTION: "));
    w.remove_exception(1);
    assert_eq!(w.options.autopickup_exceptions.len(), 2);
    assert_eq!(w.options.autopickup_exceptions[1].pattern, "lizard");
}

// C: makedefs.c do_data; files.c display_file
#[test]
fn the_packed_texts_are_c_s_files() {
    let entries = texts::entries();
    assert_eq!(entries.len(), 515);
    assert_eq!(entries[0].keys, ["abbot"]);
    assert!(entries[0].lines[0].starts_with("\tFor it had been"));
    let orc = entries.iter().find(|e| e.keys.contains(&"orc*")).unwrap();
    assert!(orc.keys[0].starts_with('~'), "{:?}", orc.keys);
    assert_eq!(entries.iter().map(|e| e.keys.len()).sum::<usize>(), 951);
    for file in [
        "help", "hh", "keyhelp", "opthelp", "optmenu", "history", "license",
    ] {
        assert!(!texts::help_text(file).unwrap().is_empty(), "{file}");
    }
}
