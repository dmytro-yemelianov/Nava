//! The menus of the options that have a few values (C `handler_*` of options.c). One pick
//! sets the value; a list of bits or classes is ticked one at a time until the menu is left.

use nethacked_data::option_defaults as d;
use nethacked_data::symbols::OBJECT_CLASS_SYMS;
use nethacked_i18n::words::Words;
use nethacked_i18n::Messages;

use super::Menu;
use crate::options::BURDEN_LETTERS;
use crate::world::SimulationWorld;

pub(super) fn has_menu(name: &str) -> bool {
    matches!(
        name, // typed: an option's name, options.c:489 parseoptions
        "autounlock"
            | "paranoid_confirmation"
            | "pickup_types"
            | "pickup_burden"
            | "sortdiscoveries"
            | "sortloot"
            | "sortvanquished"
            | "whatis_coord"
            | "whatis_filter"
            | "menu_objsyms"
            | "number_pad"
            | "perminv_mode"
            | "versinfo"
    )
}

pub(super) fn mark(on: bool) -> &'static str {
    if on {
        "[X]"
    } else {
        "[ ]"
    }
}

impl SimulationWorld {
    /// The rows of `name`'s values, and the menu's title.
    pub(super) fn choice_menu(&self, menu: &mut Menu, name: &str) -> String {
        let loc = self.locale;
        let heading = |en| Words::HelpHeading.say(en, loc).to_string();
        if let Some(title) = self.list_menu(menu, name) {
            return title;
        }
        if let Some(title) = self.screen_menu(menu, name) {
            return title;
        }
        // typed: an option's name, options.c:489 parseoptions
        match name {
            "autounlock" => {
                self.unlock_rows(menu);
                Words::HelpHeading.fill("Select '%s' actions:", &[name], loc)
            }
            "paranoid_confirmation" => {
                self.paranoid_rows(menu);
                heading("Actions requiring extra confirmation:")
            }
            "pickup_types" => {
                self.class_rows(menu);
                heading("Autopickup what?")
            }
            "pickup_burden" => {
                self.burden_rows(menu);
                heading("Select encumbrance level:")
            }
            "sortloot" => {
                self.sortloot_rows(menu);
                heading("Select loot sorting type:")
            }
            "sortdiscoveries" => {
                self.disco_order_rows(menu);
                Messages::ordering_of_discoveries(loc).to_string()
            }
            "sortvanquished" => {
                self.vanquished_rows(menu);
                Messages::vanq_order_prompt(true, loc).to_string()
            }
            "whatis_filter" => {
                self.filter_rows(menu);
                heading("Select location filtering when going for next/previous map position:")
            }
            _ => {
                self.coord_rows(menu);
                Words::OptionName.say(name, loc).to_string()
            }
        }
    }

    /// A row that sets `name` to `value` and goes back, under the first letter of `value`.
    pub(super) fn pick_row(&self, menu: &mut Menu, name: &str, value: &str, on: bool, text: &str) {
        let action = format!("s:{name}:{name}:{value}");
        let text = format!("{} {text}", mark(on));
        menu.row(value.chars().next(), text, action);
    }

    // C: options.c handler_autounlock
    fn unlock_rows(&self, menu: &mut Menu) {
        let bits = self.options.autounlock;
        for (i, word) in d::UNLOCK_TYPES.iter().enumerate() {
            let flipped = bits ^ (1 << i);
            let words = d::UNLOCK_TYPES.iter().enumerate();
            let words = words.filter(|(at, _)| flipped & (1 << at) != 0);
            let words: Vec<&str> = words.map(|(_, w)| *w).collect();
            let value = match words.is_empty() {
                true => "none".to_string(),
                false => words.join("+"),
            };
            let shown = Words::OptionValue.say(word, self.locale);
            let text = format!("{} {shown}", mark(bits & (1 << i) != 0));
            let action = format!("t:autounlock:autounlock:{value}");
            menu.row(word.chars().next(), text, action);
        }
    }

    // C: options.c handler_paranoid_confirmation
    fn paranoid_rows(&self, menu: &mut Menu) {
        let bits = self.options.paranoid_confirmation;
        let single = d::PARANOIA.iter().filter(|p| p.mask.count_ones() == 1);
        for p in single.filter(|p| p.mask != d::PARANOID_BONES || self.wizard()) {
            let on = bits & p.mask != 0;
            let name = Words::OptionValue.say(p.name, self.locale);
            let help = Words::OptionValue.say(p.help, self.locale);
            let sign = if on { '-' } else { '+' };
            let action = format!(
                "t:paranoid_confirmation:paranoid_confirmation:{sign}{}",
                p.name
            );
            let text = format!("{} {name}: {help}", mark(on));
            menu.row(p.name.chars().next(), text, action);
        }
    }

    // C: options.c optfn_pickup_types (choose_classes_menu)
    fn class_rows(&self, menu: &mut Menu) {
        let picked = &self.options.pickup_types;
        for symbol in self.options.packorder.chars() {
            let Some(class) = OBJECT_CLASS_SYMS.iter().find(|s| s.symbol == symbol) else {
                continue;
            };
            let on = picked.contains(symbol);
            // C's menu gives the picked ones back in the order of its rows
            let order = self.options.packorder.chars();
            let ticked = order.filter(|c| picked.contains(*c) != (*c == symbol));
            let mut types: String = ticked.collect();
            if types.is_empty() {
                types.push('a'); // all
            }
            let name = Messages::class_name(class.class, self.locale);
            let action = format!("t:pickup_types:pickup_types:{types}");
            menu.row(None, format!("{} {symbol} {name}", mark(on)), action);
        }
    }

    // C: options.c handler_pickup_burden
    fn burden_rows(&self, menu: &mut Menu) {
        let rows = d::BURDEN_TYPES.iter().zip(BURDEN_LETTERS.chars());
        for (i, (word, letter)) in rows.enumerate() {
            let on = usize::from(self.options.pickup_burden) == i;
            let text = Words::OptionValue.say(word, self.locale);
            self.pick_row(menu, "pickup_burden", &letter.to_string(), on, text);
        }
    }

    // C: options.c handler_sortloot
    fn sortloot_rows(&self, menu: &mut Menu) {
        for word in d::SORTLOOT_TYPES {
            let on = word.starts_with(self.options.sortloot);
            let text = Words::OptionValue.say(word, self.locale);
            self.pick_row(menu, "sortloot", word, on, text);
        }
    }

    // C: o_init.c choose_disco_sort
    fn disco_order_rows(&self, menu: &mut Menu) {
        for (letter, text) in Messages::disco_orders(self.locale) {
            let on = self.options.discosort == letter;
            self.pick_row(menu, "sortdiscoveries", &letter.to_string(), on, &text);
        }
    }

    // C: insight.c set_vanq_order
    fn vanquished_rows(&self, menu: &mut Menu) {
        for (mode, letter, text) in self.vanq_order_menu(true).1 {
            let on = self.options.vanq_sortmode == mode;
            self.pick_row(menu, "sortvanquished", &letter.to_string(), on, text);
        }
    }

    // C: options.c handler_whatis_coord
    fn coord_rows(&self, menu: &mut Menu) {
        let rows = [
            ("c", "compass ('east' or '3s' or '2n,4w')"),
            ("f", "full compass ('east' or '3south' or '2north,4west')"),
            ("m", "map <x,y>"),
            ("s", "screen [row,column]"),
            ("n", "none (no coordinates displayed)"),
        ];
        for (letter, text) in rows {
            let on = self.options.getpos.coord.to_string() == letter;
            let text = Words::OptionValue.say(text, self.locale);
            self.pick_row(menu, "whatis_coord", letter, on, text);
        }
    }

    // C: options.c handler_whatis_filter
    fn filter_rows(&self, menu: &mut Menu) {
        let rows = [
            ("n", "no filtering"),
            ("v", "in view only"),
            ("a", "in same area"),
        ];
        for (letter, text) in rows {
            let on = self.options.getpos.filter.to_string() == letter;
            let text = Words::OptionValue.say(text, self.locale);
            self.pick_row(menu, "whatis_filter", letter, on, text);
        }
    }
}
