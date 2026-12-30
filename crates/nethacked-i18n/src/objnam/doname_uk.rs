//! The Ukrainian `doname`: the same facts as C's, after the name. A state is a
//! word in parentheses that agrees with the name.

use nethacked_types::{Buc, ItemClass, Locale};

use super::corpse::{corpse_of_uk, sex_uk};
use super::doname::{charges, is_empty, shown_buc, slot_words, unpaid_suffix};
use super::view::{MonView, ObjKind, ObjView};
use super::worn::{bound_words, WornPhrase};
use super::xname::xname;
use crate::declension::agreeing;
use crate::t_monster;

pub(super) fn doname_uk(o: &ObjView) -> String {
    let mut s = xname(o, Locale::Uk);
    if matches!(o.typ.kind, ObjKind::Corpse) {
        if let Some(m) = &o.monster {
            let sex = o.corpse_female().filter(|_| o.corpse_gender);
            let sex = sex.map_or(String::new(), |f| format!(" ({})", sex_uk(f)));
            let whose = corpse_of_uk(&t_monster(&m.name, Locale::Uk));
            s = s.replacen("труп", &format!("{whose}{sex}"), 1);
        }
    }
    if o.quan != 1 {
        s = crate::declension::counted_form(2, &s);
    }
    if shows_spe(o) {
        s = format!("{s} {:+}", o.spe);
    }
    if o.quan != 1 {
        s = format!("{s} ({} шт.)", o.quan);
    }
    let marks = marks(o, &s);
    if !marks.is_empty() {
        s = format!("{s} ({})", marks.join(", "));
    }
    if shows_charges(o) {
        s.push_str(&charges(o));
    }
    s.push_str(o.bound.map_or("", |b| bound_words(b, Locale::Uk)));
    s + &slot_words(o, Locale::Uk) + &unpaid_suffix(o, Locale::Uk)
}

/// The enchantment stands before the name of a weapon or armor, and of a
/// charged ring (objnam.c:1423, 1497).
fn shows_spe(o: &ObjView) -> bool {
    let ring = o.typ.class == ItemClass::Ring || o.typ.kind == ObjKind::MeatRing;
    let arms = matches!(o.typ.class, ItemClass::Weapon | ItemClass::Armor) || o.weptool;
    o.is_known() && (arms || (ring && o.typ.charged))
}

/// A wand's or a charged tool's "(0:5)".
fn shows_charges(o: &ObjView) -> bool {
    let special = matches!(
        o.typ.kind,
        ObjKind::Candelabrum | ObjKind::Lamp | ObjKind::Candle
    );
    let tool = o.typ.class == ItemClass::Tool && !o.weptool && o.typ.charged;
    o.typ.class == ItemClass::Wand || (tool && !special && o.worn != WornPhrase::BeingWorn)
}

fn marks(o: &ObjView, name: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut mark = |on: bool, word: &str| {
        if on {
            // "=" opens a mark with a gender of its own
            out.push(match word.strip_prefix('=') {
                Some(own) => own.to_owned(),
                None => agreeing(word, name, o.quan != 1),
            });
        }
    };
    mark(is_empty(o), "порожній");
    let buc = shown_buc(o);
    mark(buc == Some(Buc::Blessed), "благословенний");
    mark(buc == Some(Buc::Cursed), "проклятий");
    mark(buc == Some(Buc::Uncursed), "непроклятий");
    let is_box = o.typ.kind == ObjKind::Box;
    mark(is_box && o.trapped && o.tknown && o.dknown, "з пасткою");
    let lock = is_box && (o.lknown || o.override_id);
    mark(lock && o.broken, "=зламаний замок");
    mark(lock && !o.broken && o.locked, "замкнений");
    mark(lock && !o.broken && !o.locked, "незамкнений");
    mark(o.greased, "змащений");
    let food = o.typ.class == ItemClass::Food;
    mark(food && o.eaten, "надкушений");
    let light = matches!(o.typ.kind, ObjKind::Lamp | ObjKind::Candle);
    mark(light && o.partly_used, "початий");
    mark((light || o.typ.kind == ObjKind::Oil) && o.lit, "горить");
    if o.typ.kind == ObjKind::Candelabrum {
        mark(true, &format!("свічок: {} із 7", o.spe));
        mark(o.lit, "горить");
    }
    if o.typ.kind == ObjKind::Egg {
        let known = |m: &&MonView| o.is_known() || m.knows_egg;
        if let Some(m) = o.monster.as_ref().filter(known) {
            mark(true, &format!("={}", t_monster(&m.name, Locale::Uk)));
            mark(o.spe == 1, "знесений вами");
        }
    }
    let contents = (o.cknown || o.override_id) && o.contents > 0;
    mark(contents, &format!("речей усередині: {}", o.contents));
    out.extend(erosion_uk(o, name));
    out
}

/// C `add_erosion_words` in Ukrainian.
fn erosion_uk(o: &ObjView, name: &str) -> Vec<String> {
    let d = o.damageable;
    let crysknife = o.typ.kind == ObjKind::Crysknife;
    let erodes = super::doname::erosion_matters(o) && d.any();
    let mut out = Vec::new();
    let agreed = |word: &str| agreeing(word, name, o.quan != 1);
    let level = |n: u8, word: &str| match n {
        2 => format!("дуже {}", agreed(word)),
        3 => format!("геть {}", agreed(word)),
        _ => agreed(word),
    };
    if erodes && !crysknife && o.oeroded > 0 {
        let word = match () {
            _ if d.rustprone => "іржавий",
            _ if d.crackable => "тріснутий",
            _ => "обгорілий",
        };
        out.push(level(o.oeroded, word));
    }
    if erodes && !crysknife && o.oeroded2 > 0 {
        let word = if d.corrodeable {
            "роз'їдений"
        } else {
            "гнилий"
        };
        out.push(level(o.oeroded2, word));
    }
    if (erodes || crysknife) && (o.rknown || o.override_id) && o.erodeproof {
        let word = match () {
            _ if crysknife => "закріплений",
            _ if d.rustprone => "захищений від іржі",
            _ if d.corrodeable => "захищений від корозії",
            _ if d.flammable => "захищений від вогню",
            _ if d.crackable => "загартований",
            _ => "захищений від гниття",
        };
        out.push(agreed(word));
    }
    out
}
