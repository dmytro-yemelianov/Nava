//! The definition of an item archetype and its wire form.

use super::ArmorDef;
use crate::items::{ItemKindId, Material, WandDir};
use nethacked_types::ItemClass;
use serde::{Deserialize, Serialize};

/// Owned definition of an item archetype.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(from = "ItemDefWire", into = "ItemDefWire")]
pub struct ItemDef {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unique: bool,
    #[serde(default)]
    pub id: Option<ItemKindId>,
    pub name: String,
    pub class: ItemClass,
    pub weight: u32,
    pub cost: u32,
    pub damage_small: (u32, u32),
    pub damage_large: (u32, u32),
    pub ac_bonus: i32,
    pub is_container: bool,
    pub is_bag_of_holding: bool,
    pub oc_magic: bool,
    pub wand_dir: Option<WandDir>,
    pub nutrition: u32,
    /// Owned C `oc_delay`; absent legacy metadata means zero, without static fallback.
    /// Zero is omitted to preserve legacy canonical JSON and hashes.
    #[serde(default, skip_serializing_if = "is_zero_weight")]
    pub oc_delay: u32,
    /// C `oc_oprop`, owned; absent never falls back to the catalog. Wire key `worn_property`.
    #[serde(rename = "worn_property", skip_serializing_if = "Option::is_none")]
    pub oprop: Option<crate::props::Prop>,
    /// Armor slot and C base AC (from `nethacked_core::ac` table); `None` for non-armor.
    pub armor: Option<ArmorDef>,
    /// C `oc_material` of an item of a pack; absent for C's own items, whose
    /// material is the catalog's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<Material>,
    /// Owned C oc_prob; custom definitions opt into content selection explicitly.
    #[serde(default)]
    pub generation_weight: u32,
    /// Serialization provenance: only omitted legacy weights use C-ID room fallback.
    /// Direct definitions and newly authored packs keep explicit zero authoritative.
    #[serde(skip)]
    #[cfg_attr(feature = "schema", schemars(skip))]
    pub generation_weight_missing: bool,
}

fn is_zero_weight(value: &u32) -> bool {
    *value == 0
}

// Wire representation retains omitted-versus-explicit-zero weights.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
struct ItemDefWire {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unique: bool,
    #[serde(default)]
    pub id: Option<ItemKindId>,
    pub name: String,
    pub class: ItemClass,
    pub weight: u32,
    pub cost: u32,
    pub damage_small: (u32, u32),
    pub damage_large: (u32, u32),
    pub ac_bonus: i32,
    pub is_container: bool,
    pub is_bag_of_holding: bool,
    pub oc_magic: bool,
    pub wand_dir: Option<WandDir>,
    pub nutrition: u32,
    /// Owned C `oc_delay`; absent legacy metadata means zero, without static fallback.
    /// Zero is omitted to preserve legacy canonical JSON and hashes.
    #[serde(default, skip_serializing_if = "is_zero_weight")]
    pub oc_delay: u32,
    /// C `oc_oprop`, owned; absent never falls back to the catalog. Wire key `worn_property`.
    #[serde(rename = "worn_property", skip_serializing_if = "Option::is_none")]
    pub oprop: Option<crate::props::Prop>,
    /// Armor slot and C base AC (from `nethacked_core::ac` table); `None` for non-armor.
    pub armor: Option<ArmorDef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<Material>,
    /// Owned C oc_prob; custom definitions opt into content selection explicitly.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generation_weight: Option<u32>,
}

impl From<ItemDefWire> for ItemDef {
    fn from(w: ItemDefWire) -> Self {
        Self {
            unique: w.unique,
            id: w.id,
            name: w.name,
            class: w.class,
            weight: w.weight,
            cost: w.cost,
            damage_small: w.damage_small,
            damage_large: w.damage_large,
            ac_bonus: w.ac_bonus,
            is_container: w.is_container,
            is_bag_of_holding: w.is_bag_of_holding,
            oc_magic: w.oc_magic,
            wand_dir: w.wand_dir,
            nutrition: w.nutrition,
            oc_delay: w.oc_delay,
            oprop: w.oprop,
            armor: w.armor,
            material: w.material,
            generation_weight: w.generation_weight.unwrap_or_default(),
            generation_weight_missing: w.generation_weight.is_none(),
        }
    }
}
impl From<ItemDef> for ItemDefWire {
    fn from(d: ItemDef) -> Self {
        Self {
            unique: d.unique,
            id: d.id,
            name: d.name,
            class: d.class,
            weight: d.weight,
            cost: d.cost,
            damage_small: d.damage_small,
            damage_large: d.damage_large,
            ac_bonus: d.ac_bonus,
            is_container: d.is_container,
            is_bag_of_holding: d.is_bag_of_holding,
            oc_magic: d.oc_magic,
            wand_dir: d.wand_dir,
            nutrition: d.nutrition,
            oc_delay: d.oc_delay,
            oprop: d.oprop,
            armor: d.armor,
            material: d.material,
            generation_weight: (!d.generation_weight_missing || d.generation_weight != 0)
                .then_some(d.generation_weight),
        }
    }
}
