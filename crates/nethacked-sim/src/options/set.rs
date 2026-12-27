//! The setter, by C's name and text: `parseoptions`' way for the options the engine keeps.
//! `name`, `!name`, `noname` and `name:value` (or `name=value`), with C's messages.
//! An abbreviation counts from C's `minmatch` characters.

use super::exceptions::AutopickupException;
use super::Options;
use crate::history::Roleplay;
use crate::world::SimulationWorld;
use nethacked_data::option_defaults::OPTION_INFO;
use nethacked_data::option_info::OptionInfo;

/// What a set option says. `accepted` is C's return of `parseoptions`; the messages are C's
/// lines, of a refusal or of the change (some accepted values say one too).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SetOutcome {
    pub accepted: bool,
    pub messages: Vec<String>,
}

impl SetOutcome {
    /// C `config_error_add` outside a config file: the line, with a period if it lacks one.
    // C: cfgfiles.c config_erradd
    pub(super) fn complain(&mut self, line: impl AsRef<str>) {
        let line = line.as_ref();
        let period = if line.ends_with(['.', '!', '?']) {
            ""
        } else {
            "."
        };
        self.messages.push(format!("{line}{period}"));
    }
}

/// The options a new game starts with, those of the start too. A frontend keeps one between
/// games.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NewGameOptions {
    pub options: Options,
    pub roleplay: Roleplay,
    /// The fruit's name as typed; `None` leaves the character's.
    pub fruit: Option<String>,
}

/// Where a value goes.
pub(super) struct Store<'a> {
    pub options: &'a mut Options,
    pub roleplay: &'a mut Roleplay,
    /// The fruit to name, which is not the options'.
    pub fruit: &'a mut Option<String>,
    /// C `go.opt_initial`: the start of a game.
    pub initial: bool,
}

/// One statement, its negation and name taken apart.
#[derive(Clone, Copy)]
pub(super) struct Change<'a> {
    pub info: &'static OptionInfo,
    pub negated: bool,
    /// The statement without the negation.
    pub opts: &'a str,
    /// C `string_for_opt`: what follows the first `:` or `=`, if anything does.
    pub value: Option<&'a str>,
    /// The name typed is the option's other one.
    pub alias: bool,
}

impl NewGameOptions {
    /// Sets one option, or several separated by commas, the last first as C does.
    // C: options.c parseoptions (`tinitial`)
    pub fn set(&mut self, text: &str) -> SetOutcome {
        let mut out = SetOutcome {
            accepted: true,
            messages: Vec::new(),
        };
        let mut store = Store {
            options: &mut self.options,
            roleplay: &mut self.roleplay,
            fruit: &mut self.fruit,
            initial: true,
        };
        for statement in text.rsplit(',') {
            parse(&mut store, statement, &mut out);
        }
        out
    }
}

impl SimulationWorld {
    /// Changes an option in a game, by C's name and text. Those of the start are refused.
    // C: options.c parseoptions
    pub fn set_option(&mut self, text: &str) -> SetOutcome {
        let mut out = SetOutcome {
            accepted: true,
            messages: Vec::new(),
        };
        let before = self.pack_options();
        let mut fruit = None;
        let mut store = Store {
            options: &mut self.options,
            roleplay: &mut self.progress.history.roleplay,
            fruit: &mut fruit,
            initial: false,
        };
        let decor = store.options.mention_decor;
        parse(&mut store, text, &mut out);
        if self.options.mention_decor != decor {
            self.move_ctx.told.prev_decor = 0; // STONE
        }
        if let Some(name) = fruit {
            out.messages.extend(self.change_fruit(&name));
        }
        // C: part of `optfn_boolean` (options.c)
        if self.pack_options() != before {
            self.reassign_loose();
        }
        out
    }
}

impl SimulationWorld {
    /// The toggles that change the pack's list, after which C letters it anew.
    fn pack_options(&self) -> [bool; 4] {
        let o = &self.options;
        [o.fixinv, o.price_quotes, o.sortpack, o.implicit_uncursed]
    }
}

/// One statement: its negation, its name and then the option's own function.
// C: options.c parseoptions
fn parse(store: &mut Store, text: &str, out: &mut SetOutcome) {
    let mut opts = text.trim();
    // BUFSZ / 2
    if opts.len() > 128 {
        out.complain("Option too long, max length is 128 characters");
        out.accepted = false;
        return;
    }
    if opts.is_empty() {
        out.complain("Empty statement");
        out.accepted = false;
        return;
    }
    let mut negated = false;
    while let Some(rest) = strip_negation(opts) {
        opts = rest;
        negated = !negated;
    }
    let sep = opts.find([':', '=']);
    let name = sep.map_or(opts, |at| opts[..at].trim_end());
    let value = sep.map(|at| &opts[at + 1..]).filter(|v| !v.is_empty());
    let Some((info, alias)) = find(name) else {
        out.complain(format!("Unknown option '{opts}'"));
        out.accepted = false;
        return;
    };
    if negated && !info.negate_ok {
        bad_negation(info.name, out);
        out.accepted = false;
        return;
    }
    let change = Change {
        info,
        negated,
        opts,
        value,
        alias,
    };
    let ok = match info.compound {
        true => super::compound::set(store, change, out),
        false => set_boolean(store, change, out),
    };
    out.accepted &= ok;
}

fn strip_negation(opts: &str) -> Option<&str> {
    if let Some(rest) = opts.strip_prefix('!') {
        return Some(rest);
    }
    let rest = opts
        .get(..2)
        .filter(|no| no.eq_ignore_ascii_case("no"))
        .map(|_| &opts[2..])?;
    Some(rest.strip_prefix('-').unwrap_or(rest))
}

/// The option a name means, and whether by its other name.
// C: options.c match_optname
fn find(name: &str) -> Option<(&'static OptionInfo, bool)> {
    let abbreviates = |o: &OptionInfo| {
        name.len() >= o.min_match
            && o.name
                .get(..name.len())
                .is_some_and(|p| p.eq_ignore_ascii_case(name))
    };
    let by_name = OPTION_INFO.iter().find(|o| abbreviates(o));
    let by_alias = || {
        OPTION_INFO
            .iter()
            .find(|o| !o.alias.is_empty() && o.alias.eq_ignore_ascii_case(name))
    };
    by_name
        .map(|o| (o, false))
        .or_else(|| by_alias().map(|o| (o, true)))
}

// C: options.c bad_negation
pub(super) fn bad_negation(name: &str, out: &mut SetOutcome) {
    out.complain(format!(
        "The {name} option may not both have a value and be negated."
    ));
}

/// The field of a boolean option.
pub(super) fn flag<'a>(
    o: &'a mut Options,
    r: &'a mut Roleplay,
    name: &str,
) -> Option<&'a mut bool> {
    // typed: an option's name, options.c:489 parseoptions
    Some(match name {
        "accessiblemsg" => &mut o.accessiblemsg,
        "acoustics" => &mut o.acoustics,
        "autodig" => &mut o.autodig,
        "autoopen" => &mut o.autoopen,
        "autopickup" => &mut o.autopickup,
        "autoquiver" => &mut o.autoquiver,
        "cmdassist" => &mut o.cmdassist,
        "confirm" => &mut o.confirm,
        "dropped_nopick" => &mut o.dropped_nopick,
        "fireassist" => &mut o.fireassist,
        "fixinv" => &mut o.fixinv,
        "goldX" => &mut o.gold_x,
        "help" => &mut o.help,
        "implicit_uncursed" => &mut o.implicit_uncursed,
        "lootabc" => &mut o.lootabc,
        "mention_decor" => &mut o.mention_decor,
        "mention_map" => &mut o.mention_map,
        "mention_walls" => &mut o.mention_walls,
        "mon_movement" => &mut o.mon_movement,
        "pickup_stolen" => &mut o.pickup_stolen,
        "pickup_thrown" => &mut o.pickup_thrown,
        "price_quotes" => &mut o.price_quotes,
        "pushweapon" => &mut o.pushweapon,
        "quick_farsight" => &mut o.quick_farsight,
        "rest_on_space" => &mut o.rest_on_space,
        "safe_pet" => &mut o.safe_pet,
        "safe_wait" => &mut o.safe_wait,
        "showrace" => &mut o.showrace,
        "sortpack" => &mut o.sortpack,
        "spot_monsters" => &mut o.spot_monsters,
        "tips" => &mut o.tips,
        "travel" => &mut o.travel,
        "verbose" => &mut o.verbose,
        "legacy" => &mut o.legacy,
        "blind" => &mut r.blind,
        "deaf" => &mut r.deaf,
        "nudist" => &mut r.nudist,
        "pauper" => &mut r.pauper,
        "reroll" => &mut r.reroll,
        _ => return None,
    })
}

/// What a boolean's value means: on, off, or none of these.
fn truth(value: &str) -> Option<bool> {
    let starts = |word: &str| {
        word.get(..value.len())
            .is_some_and(|p| p.eq_ignore_ascii_case(value))
    };
    let number = value
        .starts_with(|c: char| c.is_ascii_digit())
        .then(|| super::compound::atoi(value));
    if starts("true") || starts("yes") || value.eq_ignore_ascii_case("on") || number == Some(1) {
        Some(true)
    } else if starts("false")
        || starts("no")
        || value.eq_ignore_ascii_case("off")
        || number == Some(0)
    {
        Some(false)
    } else {
        None
    }
}

// not modelled: what a change does besides: `update_rest_on_space` (W1),
// `a11y.msg_loc` of accessiblemsg (L2)
// C: options.c optfn_boolean
fn set_boolean(store: &mut Store, change: Change, out: &mut SetOutcome) -> bool {
    let name = change.info.name;
    if !store.initial && change.info.start_only {
        return false;
    }
    let mut on = !change.negated;
    if let Some(value) = change.value {
        if change.negated {
            out.complain(format!(
                "Negated boolean '{name}' should not have a parameter"
            ));
            return false;
        }
        let Some(said) = truth(value) else {
            out.complain(format!("'{}' is not valid for a boolean", change.opts));
            return false;
        };
        on = said;
    }
    let Some(field) = flag(store.options, store.roleplay, name) else {
        return false;
    };
    *field = on;
    // typed: options.c:5290
    if name == "pauper" {
        store.roleplay.nudist = on;
    }
    if !store.initial {
        let state = if on { "on" } else { "off" };
        out.messages
            .push(format!("'{name}' option toggled {state}."));
    }
    true
}

/// The newest first, as `add_autopickup_exception` links them.
pub(super) fn push_exception(options: &mut Options, one: AutopickupException) {
    options.autopickup_exceptions.insert(0, one);
}
