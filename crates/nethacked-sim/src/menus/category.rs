//! The menu of kinds of objects (C `pickup.c query_category`) and the filter
//! its picks make (`allow_category`).

use nethacked_data::object_tables::DEF_INV_ORDER;
use nethacked_i18n::{Category, Messages};
use nethacked_types::ItemClass;
use serde::{Deserialize, Serialize};

use super::{MenuLine, MenuObj};
use crate::question::row_letter;
use crate::world::SimulationWorld;

/// What a category menu lists besides the classes (C's `qflags` of
/// `query_category`).
#[derive(Debug, Clone, Copy, Default)]
pub struct CategoryFlags {
    /// `WORN_TYPES`: only what is worn, wielded or readied counts.
    pub worn: bool,
    /// `ALL_TYPES`.
    pub all_types: bool,
    /// `BILLED_TYPES`: something used up is still on the shop's bill.
    pub billed: bool,
    /// `JUSTPICKED`.
    pub justpicked: bool,
    /// `INCLUDE_VENOM`.
    pub venom: bool,
    /// `CHOOSE_ALL`.
    pub choose_all: bool,
    /// The line under `A` is shown: always with `cmdassist`, else the first time only.
    pub hint: bool,
    /// `A` is asked about again (`paranoid_confirmation:Autoall`).
    pub verify_all: bool,
}

/// One pick of the category menu (C `menu_item.item.a_int`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pick {
    /// `A`: every object the other picks let through, without a second menu.
    Auto,
    /// `ALL_TYPES_SELECTED`.
    All,
    Class(ItemClass),
    /// `u`.
    Unpaid,
    /// `x`.
    UsedUp,
    /// `B`, `U`, `C` or `X`.
    Bucx(char),
    /// `P`.
    JustPicked,
}

impl Pick {
    /// Whether `I` lists `obj` after this pick.
    // C: invent.c this_type_only
    pub fn this_type_only(self, w: &SimulationWorld, obj: MenuObj) -> bool {
        match self {
            Self::Class(c) => obj.class(w) == c,
            Self::Bucx(state) => obj.bucx(w) == state,
            Self::JustPicked => obj.justpicked(w),
            Self::Auto | Self::All | Self::Unpaid | Self::UsedUp => false,
        }
    }
}

/// What `query_category` has to ask.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CategoryMenu {
    /// One class with one state is picked without asking; none, of an empty list.
    Only(Option<Pick>),
    Lines(Vec<MenuLine<Pick>>),
}

impl SimulationWorld {
    /// The kinds of the objects `objs`: the classes there are, then what is unpaid, the states
    /// of curse and what was just picked up (C's `UNPAID_TYPES | BUCX_TYPES`, which every
    /// caller passes).
    // C: pickup.c query_category, count_categories
    pub fn category_menu(&mut self, objs: &[MenuObj], flags: CategoryFlags) -> CategoryMenu {
        let w = &*self;
        let mut listed = objs.to_vec();
        listed.retain(|obj| !flags.worn || obj.is_worn(w));
        let present = |c: &ItemClass| listed.iter().any(|obj| obj.class(w) == *c);
        let mut classes: Vec<ItemClass> = DEF_INV_ORDER.iter().copied().filter(present).collect();
        let ccount = classes.len();
        if flags.venom && present(&ItemClass::Venom) {
            classes.push(ItemClass::Venom); // not in inv_order, so not counted
        }
        let unpaid = objs.iter().any(|obj| obj.count_unpaid(w) > 0);
        let of_state = |b: &char| listed.iter().any(|obj| obj.bucx(w) == *b);
        let states: Vec<char> = ['B', 'C', 'U', 'X'].into_iter().filter(of_state).collect();
        if ccount == 1 && !unpaid && !flags.billed && states.len() <= 1 {
            let only = listed.first().map(|obj| Pick::Class(obj.class(w)));
            return CategoryMenu::Only(only);
        }
        let mut rows = match flags.choose_all {
            true => auto_rows(w, flags, ccount > 1),
            false => Vec::new(),
        };
        rows.extend(class_rows(w, &classes, flags, ccount > 1));
        let mut others = Vec::new();
        others.extend(unpaid.then_some(Pick::Unpaid));
        others.extend(flags.billed.then_some(Pick::UsedUp));
        others.extend(states.into_iter().map(Pick::Bucx));
        let mut others: Vec<_> = others.into_iter().map(|p| other_row(w, p)).collect();
        others.extend(
            flags
                .justpicked
                .then(|| justpicked_row(self, objs))
                .flatten(),
        );
        if !others.is_empty() {
            rows.push(MenuLine::note(""));
        }
        rows.append(&mut others);
        CategoryMenu::Lines(rows)
    }
}

/// The row `A`, C's hint on it and the blank line.
// C: part of `query_category` (pickup.c)
fn auto_rows(w: &SimulationWorld, flags: CategoryFlags, several: bool) -> Vec<MenuLine<Pick>> {
    let [all, ignored, implied] = Messages::auto_select_all(w.locale);
    let mut rows = vec![MenuLine::choice(Pick::Auto, all, "A")];
    let hint = match flags.verify_all {
        true => (flags.all_types && several).then_some(implied),
        false => Some(ignored),
    };
    rows.extend(hint.filter(|_| flags.hint).map(MenuLine::note));
    rows.push(MenuLine::note(""));
    rows
}

/// The rows of the classes: C gives them `a`, `b` and so on itself, after the
/// row for all of them, and the symbol of the class as the second key.
// C: part of `query_category` (pickup.c)
fn class_rows(
    w: &SimulationWorld,
    classes: &[ItemClass],
    flags: CategoryFlags,
    several: bool,
) -> Vec<MenuLine<Pick>> {
    let mut letters = (0..).map(|i| row_letter(i).to_string());
    let mut rows = Vec::new();
    if flags.all_types && several {
        let all = match flags.worn {
            true => Category::AllWorn,
            false => Category::All,
        };
        let text = Messages::category_row(all, w.locale);
        let letter = letters.next().unwrap_or_default();
        rows.push(MenuLine::choice(Pick::All, text, letter));
    }
    rows.extend(classes.iter().zip(letters).map(|(c, letter)| {
        let text = Messages::let_to_name(Some(*c), false, w.locale);
        MenuLine::choice(Pick::Class(*c), text, format!("{letter}{}", c.symbol()))
    }));
    rows
}

/// A row below the classes: unpaid, used up, or a state of curse.
// C: part of `query_category` (pickup.c)
fn other_row(w: &SimulationWorld, pick: Pick) -> MenuLine<Pick> {
    let (category, key) = match pick {
        Pick::Unpaid => (Category::Unpaid, 'u'),
        Pick::UsedUp => (Category::UsedUp, 'x'),
        Pick::Bucx('B') => (Category::Blessed, 'B'),
        Pick::Bucx('C') => (Category::Cursed, 'C'),
        Pick::Bucx('U') => (Category::Uncursed, 'U'),
        _ => (Category::Unknown, 'X'),
    };
    let text = Messages::category_row(category, w.locale);
    MenuLine::choice(pick, text, key)
}

/// The row of what was just picked up, which names the object when it is one.
// C: pickup.c count_justpicked, find_justpicked; part of `query_category`
fn justpicked_row(w: &mut SimulationWorld, objs: &[MenuObj]) -> Option<MenuLine<Pick>> {
    let mut picked = objs.to_vec();
    picked.retain(|obj| obj.justpicked(w));
    let text = match picked.as_slice() {
        [] => return None,
        [one] => {
            let name = one.doname(w);
            Messages::just_picked_up(&name, w.locale)
        }
        _ => Messages::category_row(Category::JustPicked, w.locale).into(),
    };
    Some(MenuLine::choice(Pick::JustPicked, text, 'P'))
}

/// What the picked categories let through (C `gv.valid_menu_classes` and the
/// filters that `add_valid_menu_class` sets).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filter {
    classes: Vec<ItemClass>,
    unpaid: bool,
    bucx: Vec<char>,
    picked: bool,
}

impl Filter {
    /// The filter of some picks. [`Pick::Auto`], [`Pick::All`] and [`Pick::UsedUp`] are the
    /// caller's.
    // C: pickup.c add_valid_menu_class
    pub fn of(picks: &[Pick]) -> Self {
        let mut f = Self::default();
        for pick in picks {
            match pick {
                Pick::Class(c) => f.classes.push(*c),
                Pick::Unpaid => f.unpaid = true,
                Pick::Bucx(b) => f.bucx.push(*b),
                Pick::JustPicked => f.picked = true,
                Pick::Auto | Pick::All | Pick::UsedUp => {}
            }
        }
        f
    }

    /// Whether a row other than a class was picked.
    pub fn beyond_classes(&self) -> bool {
        self.unpaid || !self.bucx.is_empty()
    }

    /// Whether the object fits one pick of each sort there is. With no pick at all nothing
    /// does, or everything with `paranoid_confirmation:Autoall`.
    // C: pickup.c allow_category
    pub fn allows(&self, w: &SimulationWorld, obj: MenuObj) -> bool {
        let by_class = !self.classes.is_empty();
        if !by_class && !self.beyond_classes() && !self.picked && !w.paranoid_auto_all() {
            return false;
        }
        let c = obj.class(w);
        if c == ItemClass::Coin && by_class {
            return self.classes.contains(&c);
        }
        (!by_class || self.classes.contains(&c))
            && (!self.unpaid || obj.count_unpaid(w) > 0)
            && (self.bucx.is_empty() || self.bucx.contains(&obj.bucx(w)))
            && (!self.picked || obj.justpicked(w))
    }
}
