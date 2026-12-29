//! The setter, by C's name and text: `parseoptions`' way for the options the engine keeps.
//! `name`, `!name`, `noname` and `name:value` (or `name=value`), with C's messages.
//! An abbreviation counts from C's `minmatch` characters.

use super::exceptions::AutopickupException;
use super::Options;
use crate::history::Roleplay;
use crate::world::SimulationWorld;
use nethacked_data::option_defaults::OPTION_INFO;
use nethacked_data::option_info::OptionInfo;
use nethacked_i18n::words::Words;
use nethacked_types::Locale;

/// What a set option says. `accepted` is C's return of `parseoptions`; the messages are C's
/// lines, of a refusal or of the change (some accepted values say one too), in `locale`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SetOutcome {
    pub accepted: bool,
    pub messages: Vec<String>,
    locale: Locale,
}

impl SetOutcome {
    /// An accepted change with nothing to say.
    pub fn done() -> Self {
        Self::new(true, Locale::En)
    }

    pub(crate) fn new(accepted: bool, locale: Locale) -> Self {
        Self {
            accepted,
            messages: Vec::new(),
            locale,
        }
    }

    /// The line of C's format `template` with `args` in place of its `%s`.
    pub(super) fn line(&self, template: &str, args: &[&str]) -> String {
        Words::Setter.fill(template, args, self.locale)
    }

    /// C `config_error_add` outside a config file: the line, with a period if it lacks one.
    // C: cfgfiles.c config_erradd
    pub(super) fn complain(&mut self, template: &str, args: &[&str]) {
        let line = self.line(template, args);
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
    /// No option of C's: the host can answer "Do you want a tutorial?", which a new game asks
    /// where C does. A bot and an API leave it off and are never asked.
    pub asks_tutorial: bool,
    /// The key by which the host's own screen turns that question off, which its note then
    /// names; `None` leaves C's note about the configuration file.
    pub tutorial_key: Option<char>,
}

/// Where a value goes.
pub(super) struct Store<'a> {
    pub options: &'a mut Options,
    pub roleplay: &'a mut Roleplay,
    /// The fruit to name, which is not the options'.
    pub fruit: &'a mut Option<String>,
    /// C `go.opt_initial`: the start of a game.
    pub initial: bool,
    /// C `give_opt_msg`: a toggle is said.
    pub told: bool,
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
        self.set_in(text, Locale::En)
    }

    /// [`Self::set`] with the complaints in `locale`.
    pub fn set_in(&mut self, text: &str, locale: Locale) -> SetOutcome {
        self.read(text.rsplit(','), locale)
    }

    /// Sets one statement, whose value may hold a comma.
    pub fn set_statement_in(&mut self, text: &str, locale: Locale) -> SetOutcome {
        self.read([text], locale)
    }

    fn read<'a>(
        &mut self,
        statements: impl IntoIterator<Item = &'a str>,
        locale: Locale,
    ) -> SetOutcome {
        let mut out = SetOutcome::new(true, locale);
        let mut store = Store {
            options: &mut self.options,
            roleplay: &mut self.roleplay,
            fruit: &mut self.fruit,
            initial: true,
            told: true,
        };
        for statement in statements {
            parse(&mut store, statement, &mut out);
        }
        out
    }
}

impl SimulationWorld {
    /// Changes an option in a game, by C's name and text. Those of the start are refused.
    // C: options.c parseoptions
    pub fn set_option(&mut self, text: &str) -> SetOutcome {
        self.change_option(text, true)
    }

    /// [`Self::set_option`]; `told` is C `give_opt_msg`, which the menu of `O` turns off.
    // C: options.c parseoptions, doset_simple
    pub(crate) fn change_option(&mut self, text: &str, told: bool) -> SetOutcome {
        let mut out = SetOutcome::new(true, self.locale);
        let before = self.pack_options();
        let mut fruit = None;
        // hers again, not a script's
        for name in text.split(',').filter_map(option_of) {
            self.progress.tutorial.script_options.remove(name);
        }
        let mut store = Store {
            options: &mut self.options,
            roleplay: &mut self.progress.history.roleplay,
            fruit: &mut fruit,
            initial: false,
            told,
        };
        let decor = store.options.mention_decor;
        parse(&mut store, text, &mut out);
        if self.options.mention_decor != decor {
            self.move_ctx.told.prev_decor = 0; // STONE
        }
        if let Some(name) = fruit {
            let said = self
                .change_fruit(&name)
                .map(|line| self.fruit_line(&line, &out));
            out.messages.extend(said);
        }
        // C: part of `optfn_boolean` (options.c)
        if self.pack_options() != before {
            self.reassign_loose();
        }
        out
    }
}

impl SimulationWorld {
    /// C `optfn_fruit`'s line, which `change_fruit` says in English, in the game's language.
    fn fruit_line(&self, english: &str, out: &SetOutcome) -> String {
        let name = &self.progress.history.fruits.pl_fruit;
        match english.starts_with("Fruit is now") {
            true => out.line("Fruit is now \"%s\".", &[name]),
            false => out.line(english, &[]),
        }
    }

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
        out.complain("Option too long, max length is 128 characters", &[]);
        out.accepted = false;
        return;
    }
    if opts.is_empty() {
        out.complain("Empty statement", &[]);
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
        out.complain("Unknown option '%s'", &[opts]);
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

/// The full name of the option a statement (`name`, `!name`, `name:value`) sets.
pub fn option_of(statement: &str) -> Option<&'static str> {
    let mut opts = statement.trim();
    while let Some(rest) = strip_negation(opts) {
        opts = rest;
    }
    let name = opts
        .find([':', '='])
        .map_or(opts, |at| opts[..at].trim_end());
    find(name).map(|(info, _)| info.name)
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
    out.complain(
        "The %s option may not both have a value and be negated.",
        &[name],
    );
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
        "autodescribe" => &mut o.getpos.autodescribe,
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
        "whatis_menu" => &mut o.getpos.menu,
        "whatis_moveskip" => &mut o.getpos.moveskip,
        "legacy" => &mut o.legacy,
        "bones" => &mut o.bones,
        "tombstone" => &mut o.end.tombstone,
        "toptenwin" => &mut o.end.toptenwin,
        "tutorial" => &mut o.tutorial,
        "blind" => &mut r.blind,
        "deaf" => &mut r.deaf,
        "nudist" => &mut r.nudist,
        "pauper" => &mut r.pauper,
        "reroll" => &mut r.reroll,
        _ => return o.shows.flag(name).or_else(|| o.screen.flag(name)),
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

// C: options.c optfn_boolean
fn set_boolean(store: &mut Store, change: Change, out: &mut SetOutcome) -> bool {
    let name = change.info.name;
    if !store.initial && change.info.start_only {
        return false;
    }
    let mut on = !change.negated;
    if let Some(value) = change.value {
        if change.negated {
            out.complain("Negated boolean '%s' should not have a parameter", &[name]);
            return false;
        }
        let Some(said) = truth(value) else {
            out.complain("'%s' is not valid for a boolean", &[change.opts]);
            return false;
        };
        on = said;
    }
    // C: options.c can_set_perm_invent
    // typed: C tells the option by its field, `&iflags.perm_invent`
    if name == "perm_invent" && on && !store.initial && store.options.screen.perminv_mode == 0 {
        store.options.screen.perminv_mode = 1;
    }
    let Some(field) = flag(store.options, store.roleplay, name) else {
        return false;
    };
    *field = on;
    // typed: options.c:434
    if name == "tutorial" {
        store.options.tutorial_set = true;
    }
    // typed: options.c:5290
    if name == "pauper" {
        store.roleplay.nudist = on;
    }
    if !store.initial && store.told {
        let state = out.line(if on { "on" } else { "off" }, &[]);
        out.messages
            .push(out.line("'%s' option toggled %s.", &[name, &state]));
    }
    true
}

/// The newest first, as `add_autopickup_exception` links them.
pub(super) fn push_exception(options: &mut Options, one: AutopickupException) {
    options.autopickup_exceptions.insert(0, one);
}
