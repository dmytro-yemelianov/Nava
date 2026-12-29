//! The current value of an option as text, for the menu of options.

use super::set::flag;
use super::{NewGameOptions, Options, PARANOID_BONES};
use crate::history::Roleplay;
use crate::world::SimulationWorld;
use nethacked_data::option_defaults as d;

/// The text of an option the engine keeps, `true` or `false` for a boolean; `None` for a name
/// that is none. The fruit is the caller's.
// C: options.c optfn_* (get_val)
fn value(o: &Options, r: Roleplay, fruit: &str, wizard: bool, name: &str) -> Option<String> {
    let (mut copy, mut roleplay) = (o.clone(), r);
    if let Some(on) = flag(&mut copy, &mut roleplay, name) {
        return Some(on.to_string());
    }
    let or = |text: &str, other: &str| match text.is_empty() {
        true => other.to_string(),
        false => text.to_string(),
    };
    // typed: an option's name, options.c:489 parseoptions
    Some(match name {
        "autounlock" => unlocks(o.autounlock),
        "boulder" => o.boulder.map(String::from).unwrap_or_default(),
        "catname" => or(&o.catname, "(none)"),
        "dogname" => or(&o.dogname, "(none)"),
        "horsename" => or(&o.horsename, "(none)"),
        "fruit" => fruit.to_string(),
        "packorder" => o.packorder.clone(),
        "paranoid_confirmation" => paranoias(o.paranoid_confirmation, wizard),
        "pickup_burden" => d::BURDEN_TYPES[usize::from(o.pickup_burden)].to_string(),
        "pickup_types" => or(&o.pickup_types, "all"),
        "pile_limit" => o.pile_limit.to_string(),
        "sortdiscoveries" => o.discosort.to_string(),
        "sortloot" => sorting(o.sortloot),
        "sortvanquished" => {
            let order = nethacked_data::achievements::VANQ_ORDERS.get(usize::from(o.vanq_sortmode));
            order.map(|row| row.0.to_string()).unwrap_or_default()
        }
        "whatis_coord" => coords(o.getpos.coord).to_string(),
        "whatis_filter" => match o.getpos.filter {
            'v' => "view".to_string(),
            'a' => "area".to_string(),
            _ => "none".to_string(),
        },
        "disclose" => super::end::disclose_value(o),
        "scores" => super::end::scores_value(o),
        "playmode" => super::end::playmode_value(o.playmode).to_string(),
        _ => return o.screen.value(name),
    })
}

fn unlocks(bits: u8) -> String {
    let on = d::UNLOCK_TYPES.iter().enumerate();
    let words: Vec<&str> = on
        .filter(|(i, _)| bits & (1 << i) != 0)
        .map(|w| *w.1)
        .collect();
    match words.is_empty() {
        true => "none".to_string(),
        false => words.join(" + "),
    }
}

fn paranoias(bits: u32, wizard: bool) -> String {
    let rows = d::PARANOIA.iter().take_while(|p| p.mask != 0);
    let shown = rows.filter(|p| bits & p.mask != 0 && (p.mask != PARANOID_BONES || wizard));
    let words: Vec<&str> = shown.map(|p| p.name).collect();
    match words.is_empty() {
        true => "none".to_string(),
        false => words.join(" "),
    }
}

fn sorting(letter: char) -> String {
    let word = d::SORTLOOT_TYPES.iter().find(|w| w.starts_with(letter));
    word.map(|w| w.to_string()).unwrap_or_default()
}

fn coords(letter: char) -> &'static str {
    match letter {
        'm' => "map",
        'c' => "compass",
        'f' => "full compass",
        's' => "screen",
        _ => "none",
    }
}

impl SimulationWorld {
    /// The current value of an option, by its full name.
    pub fn option_value(&self, name: &str) -> Option<String> {
        let history = &self.progress.history;
        let fruit = &history.fruits.pl_fruit;
        value(&self.options, history.roleplay, fruit, self.wizard(), name)
    }
}

impl NewGameOptions {
    /// The value a new game would start with.
    pub fn value(&self, name: &str) -> Option<String> {
        let fruit = self.fruit.as_deref().unwrap_or(d::FRUIT);
        value(&self.options, self.roleplay, fruit, false, name)
    }
}
