//! What the status shows of her weapon, her armor and the ground under her, each only where its
//! option is on (`weaponstatus`, `armorstatus`, `terrainstatus`).

use nethacked_arena::ItemId;
use nethacked_core::ac::ArmorSlot;
use nethacked_data::mondata::humanoid;
use nethacked_data::symbols::cmap::*;
use nethacked_data::ItemKindId as K;
use nethacked_i18n::words::Words;
use nethacked_types::{DoorState, ItemClass, Skill, Tile};

use crate::weapon::{is_weptool, weapon_type};
use crate::world::SimulationWorld;

/// C `terrain_descr[]`, by `levl[][].typ`, as far as `CLOUD`.
// C: botl.c terrain_descr
const TERRAIN: [&str; 37] = [
    "Stone",
    "Wall",
    "Wall",
    "Wall",
    "Wall",
    "Wall",
    "Wall",
    "Wall",
    "Wall",
    "Wall",
    "Wall",
    "Wall",
    "Portcullis",
    "Tree",
    "Wall",
    "Stone",
    "Pool",
    "Moat",
    "Water",
    "(gap)",
    "Lava",
    "LavaWall",
    "Bars",
    "Doorway",
    "Corridor",
    "Room",
    "Stairs",
    "Ladder",
    "Fountain",
    "Throne",
    "Sink",
    "Grave",
    "Altar",
    "Ice",
    "Bridge",
    "Air",
    "Cloud",
];

/// The first letter in capital (C `upstart`, `highc`).
fn upstart(text: &str) -> String {
    let mut chars = text.chars();
    let first = chars.next().map(|c| c.to_uppercase().to_string());
    first.unwrap_or_default() + chars.as_str()
}

impl SimulationWorld {
    /// The weapon she wields, as one word: "Sword", "2H-Axe", "Bare-hnds".
    // C: botl.c weapon_status
    pub fn weapon_status(&self) -> String {
        let say = |en| Words::StatusField.say(en, self.locale);
        let Some(uwep) = self.uwep().and_then(|id| self.weapon_obj(id)) else {
            let bare = match self.youmonst_data() {
                _ if self.worn_in(ArmorSlot::Gloves).is_some() => "Empty-hnd",
                Some(form) if humanoid(form) => "Bare-hnds",
                _ => "No-weapon",
            };
            return say(bare).to_string();
        };
        let skill = weapon_type(Some(&uwep));
        let riding = self.hero.mount.is_some();
        if self.worn.twoweap {
            let second = self.uswapwep().and_then(|id| self.weapon_obj(id));
            let second = second.and_then(|o| weapon_type(Some(&o)));
            let lance = skill == Some(Skill::Lance) || second == Some(Skill::Lance);
            let both = if riding && lance {
                "Dual+joust"
            } else {
                "Dual-weps"
            };
            return say(both).to_string();
        }
        let descr = self.weapon_descr(&uwep);
        let word = match skill {
            Some(Skill::Lance) if riding => "joust",
            _ if uwep.otyp == Some(K::AKLYS) => "aklys",
            _ if self.is_sword(Some(uwep.id)) => "sword",
            Some(Skill::Quarterstaff) => "staff",
            Some(Skill::MorningStar) => "mrng-star",
            Some(Skill::Polearms) => "pole",
            Some(Skill::UnicornHorn) => "unihorn",
            _ if uwep.otyp == Some(K::CREAM_PIE) => "pie",
            _ => descr.as_str(),
        };
        let weapon = uwep.class == ItemClass::Weapon || is_weptool(uwep.class, uwep.skill);
        let hands = if weapon && uwep.bimanual {
            say("2H-")
        } else {
            ""
        };
        format!("{hands}{}", upstart(say(word))).replace(' ', "-")
    }

    /// The armor she wears: one piece by name, more by their letters, and a plus where a
    /// thing of hers adds to its magic cancellation.
    // C: botl.c armor_status
    pub fn armor_status(&self) -> String {
        use ArmorSlot as S;
        let helm = self.worn_in(S::Helmet);
        let pieces = [
            (S::Gloves, "gloves", 'G'),
            (S::Cloak, "cloak", 'C'),
            (S::Suit, "suit", 'A'),
            (S::Shirt, "shirt", 'U'),
            (
                S::Helmet,
                helm.map_or("", |id| self.helm_simple_name(id)),
                'H',
            ),
            (S::Boots, "boots", 'B'),
            (S::Shield, "shield", 'S'),
        ];
        let worn = pieces.iter().filter(|p| self.worn_in(p.0).is_some());
        let worn: Vec<_> = worn.collect();
        let say = |en| Words::StatusField.say(en, self.locale);
        let mut text = match worn[..] {
            [] => say("naked").to_string(),
            [(_, name, _)] => say(name).to_string(),
            _ => worn.iter().map(|p| p.2).collect(),
        };
        if self.wears_protection(helm) {
            text.push('+');
        }
        upstart(&text)
    }

    /// Whether she has on one of the sources of protection that C looks for.
    // C: part of botl.c armor_status
    fn wears_protection(&self, helm: Option<ItemId>) -> bool {
        let is = |id: Option<ItemId>, kind| id.is_some_and(|id| self.otyp(id) == Some(kind));
        let worn = self.worn();
        is(worn.uright, K::RIN_PROTECTION)
            || is(worn.uleft, K::RIN_PROTECTION)
            || is(worn.uamul, K::AMULET_OF_GUARDING)
            || is(self.worn_in(ArmorSlot::Cloak), K::CLOAK_OF_PROTECTION)
            || self.is_art(helm, "ART_MITRE_OF_HOLINESS")
            || self.is_art(self.uwep(), "ART_TSURUGI_OF_MURAMASA")
    }

    /// The ground where she stands, as she last saw it: "Floor", "Open-door", "Stairs".
    // C: hack.c classify_terrain
    pub fn terrain_status(&self) -> String {
        let here = self.hero_coord();
        let saw = self.level.last_seen.get(&here).and_then(|s| s.ground);
        let now = self.ground_at(here);
        let word = match saw {
            _ if self.plight.uinwater => "Submerged",
            None => self.stone_word(),
            Some(saw) if (saw.sym, saw.moat) == (now.sym, now.moat) => {
                self.terrain_word(self.level.get_tile(here))
            }
            Some(saw) if saw.moat => self.terrain_word(&Tile::Moat),
            Some(saw) => self.remembered_word(saw.sym as usize),
        };
        Words::StatusField.say(word, self.locale).to_string()
    }

    fn stone_word(&self) -> &'static str {
        match self.level.flags.arboreal {
            true => "Tree",
            false => "Stone",
        }
    }

    /// The word for `tile`; what a raised drawbridge spans is all that C's `lastseentyp` has of it.
    // C: part of hack.c classify_terrain; dungeon.c update_lastseentyp
    fn terrain_word(&self, tile: &Tile) -> &'static str {
        let topology = &self.dungeon.topology;
        match tile {
            Tile::Stone => self.stone_word(),
            Tile::Corr | Tile::Room if self.is_earthlevel() => "Ground",
            Tile::Corr | Tile::Room => "Floor",
            Tile::Door { state, trapped } => match state {
                DoorState::Open => "Open-door",
                DoorState::Closed | DoorState::Locked => "Shut-door",
                _ if *trapped => "Shut-door",
                _ => "Doorway",
            },
            Tile::Drawbridge { open: false, .. } => {
                let under = self.db_under_typ(self.hero_coord());
                self.terrain_word(&under.unwrap_or(Tile::Stone))
            }
            Tile::Moat if self.at_level(topology.medusa_level) => "Sea",
            Tile::Moat if self.at_level(topology.juiblex_level) => "Swamp",
            Tile::Water if !self.is_waterlevel() => "WaterWall",
            tile => TERRAIN[usize::from(tile.typ())],
        }
    }

    /// The word for ground that has changed since she saw it as `sym`.
    #[allow(non_upper_case_globals)] // C names the symbols so
    fn remembered_word(&self, sym: usize) -> &'static str {
        match sym {
            S_stone => self.stone_word(),
            S_vwall..=S_trwall => "Wall",
            S_ndoor..=S_hcdoor => match self.level.get_tile(self.hero_coord()) {
                door @ Tile::Door { .. } => self.terrain_word(door),
                _ => "Doorway",
            },
            S_bars => "Bars",
            S_tree => "Tree",
            S_room..=S_engrcorr => self.terrain_word(&Tile::Room),
            S_upstair | S_dnstair | S_brupstair | S_brdnstair => "Stairs",
            S_upladder | S_dnladder | S_brupladder | S_brdnladder => "Ladder",
            S_altar => "Altar",
            S_grave => "Grave",
            S_throne => "Throne",
            S_sink => "Sink",
            S_fountain => "Fountain",
            S_pool => "Pool",
            S_ice => "Ice",
            S_lava => "Lava",
            S_lavawall => "LavaWall",
            S_vodbridge | S_hodbridge => "Bridge",
            S_vcdbridge | S_hcdbridge => "Portcullis",
            S_air => "Air",
            S_cloud => "Cloud",
            _ => self.terrain_word(&Tile::Water),
        }
    }
}

#[cfg(test)]
mod tests;
