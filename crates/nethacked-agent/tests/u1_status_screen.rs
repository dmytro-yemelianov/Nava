//! U1: the status as the screen shows it under the options of `O`.
//!
//! C reference: `wintty.c` twolineorder, threelineorder, render_status
//! (`hitpointbar`), `botl.c` repad_with_dashes.

use nethacked_agent::{AgentSession, BarSpan};
use nethacked_arena::ActorSex;
use nethacked_data::roles::{CharacterConfig, RoleId};
use nethacked_types::Locale;

fn valkyrie(options: &[&str]) -> AgentSession {
    let mut s = AgentSession::new_with_character(3, CharacterConfig::default()).unwrap();
    for option in options {
        s.set_option(option);
    }
    let w = s.world_mut();
    w.player_gold = 0;
    w.arena.actors.get_mut(w.player_id).unwrap().ac = 6;
    s
}

#[test]
fn with_no_option_the_screen_has_the_classic_lines() {
    let s = valkyrie(&[]);
    let shown = s.screen_status(80, true, false);
    assert_eq!(shown.lines, s.status_lines(80, true, false).to_vec());
    assert_eq!(shown.bar, None);
}

#[test]
fn the_extra_fields_follow_the_conditions_and_the_version_ends_the_line() {
    let s = valkyrie(&["weaponstatus", "armorstatus", "terrainstatus", "showvers"]);
    let st = s.status();
    let shown = s.screen_status(80, false, false);
    let extras = format!(
        " {} {} {}",
        st.weapon.unwrap(),
        st.armor.unwrap(),
        st.terrain.unwrap()
    );
    let two = &shown.lines[1];
    assert!(two.contains(&extras), "{two}");
    assert!(two.ends_with(&st.version.unwrap()), "{two}");
    assert_eq!(two.chars().count(), 79, "{two}");
}

#[test]
fn three_lines_move_the_alignment_and_the_level() {
    let mut s = valkyrie(&["statuslines:3", "weaponstatus"]);
    for locale in [Locale::En, Locale::Uk] {
        s.world_mut().locale = locale;
        let st = s.status();
        let shown = s.screen_status(80, true, false);
        let [one, two, three] = &shown.lines[..] else {
            panic!("{:?}", shown.lines)
        };
        assert!(!one.contains(&st.align), "{one}");
        assert!(two.starts_with(&format!(" {} $:0", st.align)), "{two}");
        assert!(three.starts_with(&st.dlvl), "{three}");
        assert!(three.ends_with(&st.weapon.unwrap()), "{three}");
    }
}

#[test]
fn conditions_of_the_third_line_stand_under_hunger() {
    let mut s = valkyrie(&["statuslines:3"]);
    s.world_mut().hero.afflictions.transient.confused = 9;
    s.world_mut().player_nutrition = 100;
    let shown = s.screen_status(80, true, false);
    let hunger = shown.lines[1].find(" Hungry");
    let hunger = hunger.unwrap_or_else(|| shown.lines[1].chars().count());
    assert_eq!(
        shown.lines[2].find(" Conf"),
        Some(hunger),
        "{:?}",
        shown.lines
    );
}

#[test]
fn the_bar_covers_the_title_and_warns_when_critical() {
    let mut s = valkyrie(&["hitpointbar"]);
    let title = s.status().title;
    let shown = s.screen_status(80, false, false);
    assert!(shown.lines[0].starts_with(&format!("[{title:<30}] St:")));
    assert_eq!(
        shown.bar,
        Some(BarSpan {
            filled: 30,
            critical: false
        })
    );
    let w = s.world_mut();
    w.arena.actors.get_mut(w.player_id).unwrap().hp = 1;
    let shown = s.screen_status(80, false, false);
    let bar = shown.bar.unwrap();
    assert!(bar.critical && bar.filled == 1, "{bar:?}");
    assert!(shown.lines[0].contains("-]"), "{}", shown.lines[0]);
}

// quest-9: the rank in Ukrainian follows the hero's gender
#[test]
fn the_rank_of_the_status_line_follows_her_gender_in_ukrainian() {
    for (sex, rank) in [(ActorSex::Male, "Копач"), (ActorSex::Female, "Копачка")] {
        let config = CharacterConfig {
            role: RoleId::Archaeologist,
            ..CharacterConfig::default()
        };
        let mut s = AgentSession::new_with_character(3, config).unwrap();
        let w = s.world_mut();
        w.locale = Locale::Uk;
        w.arena.actors.get_mut(w.player_id).unwrap().sex = Some(sex);
        let title = s.status().title;
        assert!(title.ends_with(rank), "{title}");
    }
}
