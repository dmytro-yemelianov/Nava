//! The row `a` of the menu of what can be done with an object: what applying it does.

use nethacked_arena::ItemId;
use nethacked_data::ItemKindId as K;
use nethacked_i18n::ApplyTo;
use nethacked_types::ItemClass;

use crate::identify::is_container;
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// What `a` does with `obj`; `None`: no row.
    // C: part of `itemactions` (iactions.c)
    pub(super) fn apply_deed(&self, obj: ItemId) -> Option<ApplyTo> {
        let otyp = self.otyp(obj)?;
        let known = self.oc_name_known(otyp);
        if let Some(plain) = plain_tool(otyp) {
            return Some(plain);
        }
        let item = &self.arena.items[obj];
        let (lit, many) = (item.obj.lamplit, item.quantity != 1);
        Some(match otyp {
            K::BAG_OF_TRICKS if known => ApplyTo::BagOfTricks,
            otyp if is_container(otyp) => ApplyTo::Container,
            K::CANDELABRUM_OF_INVOCATION => ApplyTo::Candelabrum { lit },
            K::WAX_CANDLE | K::TALLOW_CANDLE => {
                let holder = self.carrying(K::CANDELABRUM_OF_INVOCATION);
                match holder.is_some_and(|o| self.spe(o) < 7) {
                    true => ApplyTo::AttachCandles { lit, many },
                    false => ApplyTo::Candles {
                        lit,
                        many,
                        name: self.simpleonames(obj),
                    },
                }
            }
            K::OIL_LAMP | K::MAGIC_LAMP | K::BRASS_LANTERN => ApplyTo::LightSource { lit },
            K::POT_OIL if known => ApplyTo::Oil { lit },
            K::HORN_OF_PLENTY if known => ApplyTo::HornOfPlenty,
            _ if (K::WOODEN_FLUTE..=K::DRUM_OF_EARTHQUAKE).contains(&otyp) => ApplyTo::Instrument,
            _ => match item.class {
                ItemClass::Coin => ApplyTo::FlipCoin,
                ItemClass::Potion => ApplyTo::DipInto { many },
                ItemClass::Wand => ApplyTo::BreakWand,
                _ => return None,
            },
        })
    }
}

/// The tools whose row goes by their type alone.
fn plain_tool(otyp: K) -> Option<ApplyTo> {
    Some(match otyp {
        K::CREAM_PIE => ApplyTo::CreamPie,
        K::BULLWHIP => ApplyTo::Bullwhip,
        K::GRAPPLING_HOOK => ApplyTo::Hook,
        K::CAN_OF_GREASE => ApplyTo::Grease,
        K::LOCK_PICK | K::CREDIT_CARD | K::SKELETON_KEY => ApplyTo::LockTool,
        K::TINNING_KIT => ApplyTo::TinningKit,
        K::LEASH => ApplyTo::Leash,
        K::SADDLE => ApplyTo::Saddle,
        K::MAGIC_WHISTLE | K::TIN_WHISTLE => ApplyTo::Whistle,
        K::EUCALYPTUS_LEAF => ApplyTo::Leaf,
        K::STETHOSCOPE => ApplyTo::Stethoscope,
        K::MIRROR => ApplyTo::Mirror,
        K::BELL | K::BELL_OF_OPENING => ApplyTo::Bell,
        K::EXPENSIVE_CAMERA => ApplyTo::Camera,
        K::TOWEL => ApplyTo::Towel,
        K::CRYSTAL_BALL => ApplyTo::CrystalBall,
        K::MAGIC_MARKER => ApplyTo::Marker,
        K::FIGURINE => ApplyTo::Figurine,
        K::UNICORN_HORN => ApplyTo::UnicornHorn,
        K::LAND_MINE | K::BEARTRAP => ApplyTo::Trap,
        K::PICK_AXE | K::DWARVISH_MATTOCK => ApplyTo::Digger,
        _ => return None,
    })
}
