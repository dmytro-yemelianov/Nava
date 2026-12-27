//! What the chronicle tells of the hero's deeds in more than one place: the
//! first break of a conduct, a new form of her own kind, a notable death.

use nethacked_arena::{ActorId, ActorSex, ItemId};
use nethacked_data::achievements::{ACH_MEDU, LL_ACHIEVE, LL_CONDUCT, LL_MINORAC, LL_UMONST};
use nethacked_data::mondata::{is_rider, nonliving, unique_corpstat};
use nethacked_data::monster_tables::SHTYPES;
use nethacked_data::role_tables::{rank_of, role_stats};
use nethacked_data::MonsterSpeciesId as M;
use nethacked_dungeon::room::rtype::SHOPBASE;
use nethacked_i18n::monnam::{x_monnam, Article, EXACT_NAME};
use nethacked_i18n::{an, Messages};
use nethacked_types::{Buc, Locale};

use crate::mkobj::species::Mndx;
use crate::world::SimulationWorld;

impl SimulationWorld {
    /// A line of the chronicle that has names in it: `text` is built with
    /// English ones, for the chronicle is English in every locale.
    // C: pline.c livelog_printf
    pub(crate) fn livelog_en(&mut self, flags: u32, text: impl FnOnce(&mut Self) -> String) {
        let line = self.in_english(text);
        self.livelog_printf(flags, line);
    }

    /// What `build` makes with the names of the English locale.
    pub(crate) fn in_english(&mut self, build: impl FnOnce(&mut Self) -> String) -> String {
        let locale = std::mem::replace(&mut self.locale, Locale::En);
        let text = build(self);
        self.locale = locale;
        text
    }

    /// A line of the first time only, as each `if (!u.uconduct.x++)` of C has
    /// it: `count` is the conduct's before this deed.
    // C: pline.c livelog_printf
    pub(crate) fn livelog_first(&mut self, count: u32, text: impl FnOnce(&mut Self) -> String) {
        if count == 0 {
            self.livelog_en(LL_CONDUCT, text);
        }
    }

    /// She has read or written: `u.uconduct.literate++` and its line.
    pub(crate) fn became_literate(&mut self, by: &str) {
        let count = self.conducts.literate;
        self.conducts.literate += 1;
        self.livelog_first(count, |_| format!("became literate by {by}"));
    }

    /// She has turned to a god: `u.uconduct.gnostic++` and its line.
    pub(crate) fn rejected_atheism(&mut self, how: impl FnOnce(&mut Self) -> String) {
        let count = self.conducts.gnostic;
        self.conducts.gnostic += 1;
        self.livelog_first(count, |w| format!("rejected atheism {}", how(w)));
    }

    /// She has another form: `u.uconduct.polyselfs++` and its line.
    pub(crate) fn changed_form(&mut self, how: impl FnOnce(&mut Self) -> String) {
        let count = self.conducts.polyselfs;
        self.conducts.polyselfs += 1;
        self.livelog_first(count, |w| {
            format!("changed form for the first time{}", how(w))
        });
    }

    /// She has killed: `u.uconduct.killer++` and its line.
    pub(crate) fn has_killed(&mut self) {
        let count = self.conducts.killer;
        self.conducts.killer += 1;
        self.livelog_first(count, |_| "killed for the first time".into());
    }

    /// The first hit with a wielded weapon; the caller has counted it. The
    /// weapon's given name is left out: it is the player's own text.
    // C: uhitm.c first_weapon_hit
    pub(crate) fn first_weapon_hit(&mut self, weapon: ItemId) {
        self.livelog_en(LL_CONDUCT, |w| {
            let item = &w.arena.items[weapon];
            let artifact = item.artifact_id.is_some() && item.obj.dknown;
            let mut name = String::new();
            if item.buc == Buc::Cursed && item.obj.bknown {
                name.push_str("cursed "); // normally supplied by doname()
            }
            if w.obj_is_pname(weapon) {
                name.push_str(&w.bare_artifactname_observe(weapon)); // fully IDed
            } else {
                name.push_str(&w.simpleonames(weapon));
                if artifact {
                    let own = w.bare_artifactname_observe(weapon);
                    name.push_str(&format!(" named {own}"));
                }
            }
            format!("hit with a wielded weapon ({name}) for the first time")
        });
    }

    /// The sex of the hero in her own form has changed.
    // C: polyself.c livelog_newform
    pub(crate) fn livelog_newform(&mut self, viapoly: bool, oldgend: i32, newgend: i32) {
        if self.hero.upolyd() || newgend == oldgend {
            return;
        }
        let Some(role) = role_stats(self.role_name()) else {
            return;
        };
        let role_of = |gend: i32| match gend != 0 {
            true => role.name_female.unwrap_or(role.name),
            false => role.name,
        };
        let rank = |gend: i32| rank_of(role, self.hero_level(), gend != 0);
        let (newrole, newrank) = (role_of(newgend), rank(newgend));
        let form = if newrole != role_of(oldgend) {
            newrole.to_string()
        } else if newrank != rank(oldgend) {
            newrank.to_string()
        } else {
            let sex = if self.flags_female() {
                "female"
            } else {
                "male"
            };
            format!("{sex} {newrank}")
        };
        let how = if viapoly {
            "polymorphed"
        } else {
            "transformed"
        };
        self.livelog_printf(LL_MINORAC, format!("{how} into {}", an(&form)));
    }

    /// A death that the chronicle tells of: Medusa's is an achievement, one of
    /// a unique monster or of a shopkeeper has a line.
    // C: mon.c logdeadmon
    pub(crate) fn logdeadmon(&mut self, mon: ActorId, mndx: Mndx) {
        let rules = std::sync::Arc::clone(&self.ruleset);
        let def = &rules.monsters[mndx];
        let died = def.id.and_then(|id| self.ending.died.get(&id));
        let mut howmany = i64::from(died.copied().unwrap_or(0));
        if def.id == Some(M::MEDUSA) && howmany == 1 {
            return self.record_achievement(ACH_MEDU as i8);
        }
        let m = &self.arena.actors[mon];
        let (isshk, revived) = (m.mon.isshk, m.mon.mrevived);
        let cleric = def.id == Some(M::HIGH_CLERIC);
        let unique = unique_corpstat(def) && !(cleric && revived);
        if !unique && (!isshk || revived) {
            return;
        }
        if isshk || cleric {
            howmany = 1; // the count of the species says nothing of this one
        }
        if !(howmany <= 3 || matches!(howmany, 5 | 10 | 25) || howmany % 50 == 0) {
            return;
        }
        let major = howmany == 1 || m.mon.iswiz || is_rider(def);
        let flags = LL_UMONST | if major { LL_ACHIEVE } else { 0 };
        let herodidit = !self.attack.mon_moving;
        let detail = self.proprietor(mon, herodidit);
        let time = Messages::nth_time(howmany);
        let killed = if nonliving(def) {
            "destroyed"
        } else {
            "killed"
        };
        // what was actually killed, even when unseen or imagined another
        let view = self.exact_view(mon, EXACT_NAME);
        let name = x_monnam(&view, Article::The, None, EXACT_NAME, false, Locale::En);
        let line = match herodidit {
            true => format!("{killed} {name}{detail}{time}"),
            false => format!("{name}{detail} has been {killed}{time}"),
        };
        self.livelog_printf(flags, line);
    }

    /// `logdeadmon`'s `shkdetail`: ", the lighting store proprietor", with a
    /// comma after it when the hero did not kill him.
    // C: part of mon.c logdeadmon
    fn proprietor(&self, mon: ActorId, herodidit: bool) -> String {
        let Some(shop) = self.shop_type_name(mon) else {
            return String::new();
        };
        let female = self.arena.actors[mon].sex == Some(ActorSex::Female);
        let who = if female { "proprietrix" } else { "proprietor" };
        let comma = if herodidit { "" } else { "," };
        format!(", the {shop} {who}{comma}")
    }

    /// C `shtypes[ESHK(shkp)->shoptype - SHOPBASE].name`.
    pub(crate) fn shop_type_name(&self, shkp: ActorId) -> Option<&'static str> {
        let m = &self.arena.actors[shkp].mon;
        let eshk = m.eshk.as_deref().filter(|_| m.isshk)?;
        let at = usize::try_from(eshk.shoptype - i32::from(SHOPBASE));
        SHTYPES.get(at.ok()?).map(|s| s.name)
    }
}
