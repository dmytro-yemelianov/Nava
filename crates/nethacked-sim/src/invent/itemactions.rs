//! The menu of what the hero can do with an object of her pack (C `iactions.c`): the
//! rows, each with its condition. `run` does what is picked.

mod apply;
mod run;

use nethacked_arena::ItemId;
use nethacked_data::{objclass_of, ItemKindId as K, WornMask};
use nethacked_dungeon::room::rtype::SHOPBASE;
use nethacked_i18n::grammar::the;
use nethacked_i18n::objnam::the_unique_obj;
use nethacked_i18n::{makeplural, ApplyTo, ItemDeed, Messages, ReadWhat, Which, WornKind};
use nethacked_types::{ItemClass, Tile};

use crate::identify::is_container;
use crate::question::{AskForm, QuestionRow, Then};
use crate::trap::parts::Part;
use crate::trap::web_fight::is_blade;
use crate::u_init::is_graystone;
use crate::weapon::{ammo_and_launcher, is_ammo, is_launcher, is_missile, is_weptool};
use crate::world::SimulationWorld;
use crate::worn::armor_mask;

/// The object that stands for the purse, which is no object of the pack.
pub(crate) const PURSE: fn() -> ItemId = ItemId::default;

/// The rows so far: the letter of each and what it does.
type Rows = Vec<(char, ItemDeed)>;

impl SimulationWorld {
    /// The menu of `obj`: it takes no time, and the pick runs the command.
    // C: iactions.c itemactions
    pub(crate) fn itemactions(&mut self, obj: ItemId) {
        if obj == PURSE() && self.player_gold == 0 {
            return;
        }
        let looks_up = self.ia_checkfile(obj);
        let rows = self.item_deeds(obj, looks_up);
        let locale = self.locale;
        let rows = rows.into_iter().map(|(letter, deed)| QuestionRow {
            item: obj,
            letter,
            text: deed.text(locale),
        });
        let form = AskForm::Menu {
            rows: rows.collect(),
            heads: Vec::new(),
        };
        let name = match obj == PURSE() {
            true => {
                self.observe_purse();
                nethacked_i18n::objnam::cxname(&self.gold_view(self.player_gold), locale)
            }
            false => {
                self.look_at_tin(obj);
                self.cxname_observe(obj)
            }
        };
        let prompt = Messages::do_what_with_item(&name, locale);
        self.ask(prompt, form, Then::ItemActions { obj, action: None });
    }

    /// The rows of the menu of `obj`, in C's order; the last one if the
    /// encyclopedia `looks_up` the object.
    // C: iactions.c itemactions
    fn item_deeds(&mut self, obj: ItemId, looks_up: bool) -> Rows {
        let mut rows = Vec::new();
        if obj == PURSE() {
            self.gold_deeds(&mut rows);
        } else {
            let buys = self.arena.items[obj].obj.unpaid && self.in_a_kept_shop();
            self.hold_deeds(obj, &mut rows);
            self.write_deeds(obj, &mut rows);
            self.stack_deeds(obj, buys, &mut rows);
            self.puton_deed(obj, &mut rows);
            self.use_deeds(obj, &mut rows);
            self.throw_deeds(obj, &mut rows);
            self.wield_deeds(obj, &mut rows);
            self.swap_deeds(obj, &mut rows);
        }
        if looks_up {
            let many = match obj == PURSE() {
                true => self.player_gold > 1,
                false => self.arena.items[obj].quantity > 1,
            };
            rows.push(('/', ItemDeed::LookUp { many }));
        }
        rows
    }

    /// The rows of the gold, which is no object here.
    // C: part of `itemactions` (iactions.c)
    fn gold_deeds(&self, rows: &mut Rows) {
        let many = self.player_gold > 1;
        rows.push(('a', ItemDeed::Apply(ApplyTo::FlipCoin)));
        rows.push(('d', ItemDeed::Drop { stack: many }));
        if self.check_invent_gold() {
            rows.push(('i', ItemDeed::Adjust));
        }
        let throw = ItemDeed::Throw {
            shoots: false,
            many,
            coins: true,
            same: false,
        };
        rows.push(('t', throw));
        if !self.cantwield() {
            let hand = self.body_part(self.player_id, Part::Hand);
            rows.push(('w', ItemDeed::WieldInHands { stack: many, hand }));
        }
    }

    fn in_a_kept_shop(&mut self) -> bool {
        let shop = self.in_rooms(self.hero_coord(), SHOPBASE);
        let keeper = shop.first().and_then(|&room| self.shop_keeper(room));
        keeper.is_some_and(|shkp| self.inhishop(shkp))
    }

    /// `-`, `a`, `c`, `C` and `d`.
    // C: part of `itemactions` (iactions.c)
    fn hold_deeds(&self, obj: ItemId, rows: &mut Rows) {
        let held = [self.uwep(), self.uswapwep(), self.uquiver()].contains(&Some(obj));
        if held {
            let weapon = self.oclass(obj) == Some(ItemClass::Weapon) || self.weptool(obj);
            let unwield = ItemDeed::Unwield {
                quivered: self.uquiver() == Some(obj),
                plural: self.is_plural(obj),
                weapon,
            };
            rows.push(('-', unwield));
        }
        if let Some(what) = self.apply_deed(obj) {
            rows.push(('a', ItemDeed::Apply(what)));
        }
        self.naming_deeds(obj, rows);
        if !self.worn_on_her(obj) {
            let stack = self.arena.items[obj].quantity > 1;
            rows.push(('d', ItemDeed::Drop { stack }));
        }
    }

    /// `otmp->owornmask & (W_ARMOR | W_ACCESSORY)`.
    fn worn_on_her(&self, obj: ItemId) -> bool {
        let mask = WornMask::W_ARMOR | WornMask::W_ACCESSORY;
        self.owornmask(obj).intersects(mask)
    }

    fn weptool(&self, obj: ItemId) -> bool {
        (self.weapon_obj(obj)).is_some_and(|w| is_weptool(w.class, w.skill))
    }

    /// `ammo_and_launcher(obj, uwep)`.
    fn shoots(&self, obj: ItemId) -> bool {
        let launcher = self.uwep().and_then(|u| self.weapon_obj(u));
        (self.weapon_obj(obj)).is_some_and(|w| ammo_and_launcher(&w, launcher.as_ref()))
    }

    // C: iactions.c item_naming_classification
    fn naming_deeds(&self, obj: ItemId, rows: &mut Rows) {
        let item = &self.arena.items[obj];
        let view = self.obj_view_unobserved(obj);
        let (unique, plural) = (the_unique_obj(&view), self.is_plural(obj));
        let dknown = item.obj.dknown;
        // name_ok
        if dknown && item.artifact_id.is_none() && self.otyp(obj) != Some(K::SPE_NOVEL) {
            let which = match (unique, plural) {
                (true, _) => Which::Unique,
                (_, true) => Which::Stack,
                _ => Which::One,
            };
            let name = ItemDeed::Name {
                named: view.oname.is_some_and(|n| !n.is_empty()),
                which,
                name: self.simpleonames(obj),
            };
            rows.push(('c', name));
        }
        // call_ok
        let Some(idx) = self.obj_idx(obj).filter(|i| self.objtyp_is_callable(*i)) else {
            return;
        };
        let uname = self.oc_uname_at(idx);
        if dknown && !(self.oc_name_known_at(idx) && uname.is_none()) {
            let name = self.simpleonames(obj);
            let name = match (unique, plural) {
                (true, _) => the(&name),
                (_, true) => name,
                _ => makeplural(&name),
            };
            let called = uname.is_some_and(|n| !n.is_empty());
            rows.push(('C', ItemDeed::Call { called, name }));
        }
    }

    /// `e`, `E` and `f`.
    // C: part of `itemactions` (iactions.c)
    fn write_deeds(&self, obj: ItemId, rows: &mut Rows) {
        use ItemClass as C;
        let many = self.arena.items[obj].quantity > 1;
        let (otyp, class) = (self.otyp(obj), self.oclass(obj));
        if otyp == Some(K::TIN) {
            let opener = self.uwep().and_then(|u| self.otyp(u)) == Some(K::TIN_OPENER);
            rows.push(('e', ItemDeed::OpenTin { many, opener }));
        } else if self.is_edible(obj) {
            rows.push(('e', ItemDeed::Eat { many }));
        }
        let hard = matches!(class, Some(C::Gem | C::Ring));
        let writes = match (otyp, class) {
            (Some(K::TOWEL), _) => Some(ItemDeed::WipeFloor),
            (Some(K::MAGIC_MARKER), _) => Some(ItemDeed::Graffiti),
            (_, Some(C::Weapon | C::Wand | C::Gem | C::Ring)) => Some(ItemDeed::Engrave {
                carves: self.weapon_obj(obj).is_some_and(|w| is_blade(&w))
                    || class == Some(C::Wand)
                    || (hard && otyp.is_some_and(|k| self.oc_tough(k))),
                surface: self.surface(self.hero_coord()),
                many,
            }),
            _ => None,
        };
        rows.extend(writes.map(|deed| ('E', deed)));
        if self.uquiver() == Some(obj) {
            let launcher = self.uwep().filter(|_| self.shoots(obj));
            let launcher = launcher.map(|u| self.simpleonames(u));
            rows.push(('f', ItemDeed::Fire { launcher, many }));
        }
    }

    /// `i`, `I`, `O` and `p`.
    // C: part of `itemactions` (iactions.c)
    fn stack_deeds(&self, obj: ItemId, buys: bool, rows: &mut Rows) {
        let stack = self.arena.items[obj].quantity > 1;
        let coins = self.oclass(obj) == Some(ItemClass::Coin);
        if !coins || self.check_invent_gold() {
            rows.push(('i', ItemDeed::Adjust));
        }
        if stack && !coins {
            rows.push(('I', ItemDeed::Split));
        }
        let altar = matches!(self.level.get_tile(self.hero_coord()), Tile::Altar { .. });
        if altar && !self.plight.uswallow {
            match self.otyp(obj) {
                Some(K::CORPSE) => rows.push(('O', ItemDeed::OfferCorpse)),
                Some(K::AMULET_OF_YENDOR | K::FAKE_AMULET_OF_YENDOR) => {
                    rows.push(('O', ItemDeed::OfferAmulet));
                }
                _ => {}
            }
        }
        if buys {
            rows.push(('p', ItemDeed::Buy { stack }));
        }
    }

    /// `P`, also where the slot is taken: the menu teaches the commands.
    // C: part of `itemactions` (iactions.c)
    fn puton_deed(&self, obj: ItemId, rows: &mut Rows) {
        if self.worn_on_her(obj) {
            return;
        }
        let otyp = self.otyp(obj);
        let deed = match (self.oclass(obj), otyp) {
            (Some(ItemClass::Amulet), _) if self.worn.uamul.is_some() => ItemDeed::AmuletWorn,
            (Some(ItemClass::Amulet), _) => ItemDeed::PutAmulet,
            (Some(ItemClass::Ring), _) | (_, Some(K::MEAT_RING)) => {
                match self.worn.uleft.is_some() && self.worn.uright.is_some() {
                    true => ItemDeed::RingsWorn {
                        finger: self.body_part(self.player_id, Part::Finger),
                    },
                    false => ItemDeed::PutRing,
                }
            }
            (_, Some(K::BLINDFOLD | K::TOWEL | K::LENSES)) => match otyp {
                _ if self.worn.ublindf.is_some() => ItemDeed::EyewearWorn,
                Some(K::LENSES) => ItemDeed::PutLenses,
                _ => ItemDeed::PutOn {
                    towel: otyp == Some(K::TOWEL),
                },
            },
            _ => return,
        };
        rows.push(('P', deed));
    }

    // C: iactions.c item_reading_classification
    fn read_deed(&self, obj: ItemId) -> Option<ReadWhat> {
        let otyp = self.otyp(obj)?;
        let known = self.oc_name_known(otyp);
        Some(match (otyp, self.oclass(obj)?) {
            (K::FORTUNE_COOKIE, _) => ReadWhat::Cookie,
            (K::T_SHIRT, _) => ReadWhat::Shirt,
            (K::ALCHEMY_SMOCK, _) => ReadWhat::Apron,
            (K::HAWAIIAN_SHIRT, _) => ReadWhat::Pattern,
            (_, ItemClass::Scroll) => ReadWhat::Scroll {
                magic: self.arena.items[obj].obj.dknown
                    && otyp != K::SCR_MAIL
                    && (otyp != K::SCR_BLANK_PAPER || !known),
            },
            (K::SPE_NOVEL, _) => ReadWhat::Novel(self.simpleonames(obj)),
            (K::SPE_BLANK_PAPER, _) if known => ReadWhat::BlankBook,
            (K::SPE_BOOK_OF_THE_DEAD, _) if known => ReadWhat::Tome,
            (_, ItemClass::Spellbook) => ReadWhat::Spellbook,
            _ => return None,
        })
    }

    /// `q`, `Q`, `r` and `R`.
    // C: part of `itemactions` (iactions.c)
    fn use_deeds(&self, obj: ItemId, rows: &mut Rows) {
        use ItemClass as C;
        let many = self.arena.items[obj].quantity > 1;
        let (otyp, class) = (self.otyp(obj), self.oclass(obj));
        if class == Some(C::Potion) {
            rows.push(('q', ItemDeed::Quaff { many }));
        }
        if matches!(class, Some(C::Gem | C::Weapon)) && self.uquiver() != Some(obj) {
            let shoots = self.shoots(obj);
            rows.push((
                'Q',
                ItemDeed::Quiver {
                    stack: many,
                    shoots,
                },
            ));
        }
        rows.extend(self.read_deed(obj).map(|what| ('r', ItemDeed::Read(what))));
        let worn = self.owornmask(obj);
        let kinds = [
            (WornMask::W_AMUL, WornKind::Amulet),
            (WornMask::W_RINGL | WornMask::W_RINGR, WornKind::Ring),
            (WornMask::W_TOOL, WornKind::Eyewear),
        ];
        let kind = kinds.into_iter().find(|(mask, _)| worn.intersects(*mask));
        rows.extend(kind.map(|(_, kind)| ('R', ItemDeed::Remove(kind))));
        match otyp {
            Some(K::OIL_LAMP | K::MAGIC_LAMP | K::BRASS_LANTERN) => {
                rows.push(('R', ItemDeed::RubLamp(self.simpleonames(obj))));
            }
            _ if class == Some(C::Gem) && is_graystone(otyp) => {
                rows.push(('R', ItemDeed::RubStone));
            }
            _ => {}
        }
    }

    /// `t`, `T` and `V`.
    // C: part of `itemactions` (iactions.c)
    fn throw_deeds(&self, obj: ItemId, rows: &mut Rows) {
        let item = &self.arena.items[obj];
        let many = item.quantity > 1;
        let otyp = self.otyp(obj);
        if !self.worn_on_her(obj) {
            let coins = otyp == Some(K::GOLD_PIECE);
            let throw = ItemDeed::Throw {
                shoots: self.shoots(obj),
                many,
                coins,
                same: self.uquiver() == Some(obj) && !(coins && many),
            };
            rows.push(('t', throw));
        }
        if self.owornmask(obj).intersects(WornMask::W_ARMOR) {
            rows.push(('T', ItemDeed::TakeOffArmor));
        }
        let holds = otyp.is_some_and(is_container) && (self.has_contents(obj) || !item.obj.cknown);
        let horn = otyp == Some(K::HORN_OF_PLENTY) && (self.spe(obj) > 0 || !item.obj.known);
        if holds || horn {
            rows.push(('T', ItemDeed::Tip));
        }
        if (otyp == Some(K::FAKE_AMULET_OF_YENDOR) && !item.obj.known)
            || item.artifact_id.is_some()
            || otyp.is_some_and(|k| objclass_of(k).unique)
            || otyp == Some(K::CRYSTAL_BALL)
        {
            rows.push(('V', ItemDeed::Invoke));
        }
    }

    /// `w` and `W`.
    // C: part of `itemactions` (iactions.c)
    fn wield_deeds(&self, obj: ItemId, rows: &mut Rows) {
        let stack = self.arena.items[obj].quantity > 1;
        let (otyp, class) = (self.otyp(obj), self.oclass(obj));
        let worn = self.worn_on_her(obj);
        if self.uwep() == Some(obj) || self.cantwield() {
            // already wielded, or she can wield nothing
        } else if class == Some(ItemClass::Weapon)
            || self.weptool(obj)
            || self.is_wet_towel(obj)
            || otyp == Some(K::HEAVY_IRON_BALL)
        {
            rows.push(('w', ItemDeed::WieldWeapon { stack }));
        } else if otyp == Some(K::TIN_OPENER) {
            rows.push(('w', ItemDeed::WieldOpener));
        } else if !worn {
            let hand = self.body_part(self.player_id, Part::Hand);
            rows.push(('w', ItemDeed::WieldInHands { stack, hand }));
        }
        if !worn && class == Some(ItemClass::Armor) {
            let mask = self.armcat(obj).map(armor_mask);
            let there = mask.and_then(|mask| self.wearmask_to_obj(mask));
            let deed = match there {
                None => ItemDeed::WearArmor,
                Some(o) => ItemDeed::ArmorWorn(self.armor_simple_name(o)),
            };
            rows.push(('W', deed));
        }
    }

    /// `x`, `X` and `z`.
    // C: part of `itemactions` (iactions.c)
    fn swap_deeds(&self, obj: ItemId, rows: &mut Rows) {
        let (wep, swap) = (self.uwep(), self.uswapwep());
        let main = wep == Some(obj);
        let deed = match main {
            true if swap.is_some() => Some(ItemDeed::SwapAlternate),
            true => Some(ItemDeed::ReadyAlternate),
            false if swap == Some(obj) => Some(ItemDeed::SwapMain),
            false => None,
        };
        rows.extend(deed.map(|deed| ('x', deed)));
        // MAYBETWOWEAPON
        let maybe = |o: Option<ItemId>| {
            let w = o.and_then(|o| self.weapon_obj(o));
            w.is_some_and(|w| {
                let (class, skill) = (w.class, w.skill);
                let missile = is_ammo(class, skill) || is_missile(class, skill);
                let fits = match class {
                    ItemClass::Weapon => !(is_launcher(class, skill) || missile),
                    _ => is_weptool(class, skill),
                };
                fits && !w.bimanual
            })
        };
        let on = self.worn.twoweap;
        let both = || self.could_twoweap() && self.worn.uarms.is_none();
        if (main || swap == Some(obj)) && (on || (both() && maybe(wep) && maybe(swap))) {
            rows.push(('X', ItemDeed::TwoWeapon { on }));
        }
        if self.oclass(obj) == Some(ItemClass::Wand) {
            rows.push(('z', ItemDeed::Zap));
        }
    }
}
