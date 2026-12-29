//! The statements that set an option again, as C's config file would write them: what a
//! frontend keeps for the next game.

use super::NewGameOptions;
use crate::world::SimulationWorld;
use nethacked_data::option_defaults as d;
use nethacked_data::option_defaults::OPTION_INFO;

/// The letters C's `optfn_pickup_burden` takes, in the order of `burdentypes[]`.
// C: options.c handler_pickup_burden
pub(crate) const BURDEN_LETTERS: &str = "ubsntl";

fn statement(name: &str, compound: bool, value: &str) -> String {
    if !compound {
        let not = if value == "true" { "" } else { "!" };
        return format!("{not}{name}");
    }
    // typed: an option's name, options.c:489 parseoptions
    let value = match name {
        "pickup_burden" => {
            let at = d::BURDEN_TYPES.iter().position(|b| *b == value);
            let letter = at.and_then(|at| BURDEN_LETTERS.chars().nth(at));
            return format!("{name}:{}", letter.unwrap_or('u'));
        }
        "pickup_types" if value == "all" => "a",
        _ => value,
    };
    format!("{name}:{value}")
}

impl SimulationWorld {
    /// The options that can change in play, each with the statement that sets its value
    /// now; `None` for a value that is the default's and for one a level's script set.
    pub fn option_statements(&self) -> Vec<(&'static str, Option<String>)> {
        let default = NewGameOptions::default();
        let in_play = OPTION_INFO.iter().filter(|o| !o.start_only);
        in_play
            .filter_map(|o| {
                let now = self.option_value(o.name)?;
                // typed: an option's name, as a configuration file has it
                let hers = !self.progress.tutorial.script_options.contains(o.name);
                let screen = &self.options.screen;
                let changed = default.value(o.name).as_ref() != Some(&now) && !now.is_empty();
                let changed = (changed || screen.off_is_said(o.name)) && hers;
                let now = screen.config_value(o.name).unwrap_or(now);
                Some((o.name, changed.then(|| statement(o.name, o.compound, &now))))
            })
            .collect()
    }
}
