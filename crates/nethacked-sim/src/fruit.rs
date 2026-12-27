//! The fruits: C `gf.ffruit`, `context.current_fruit`, `flags.made_fruit` and
//! `svp.pl_fruit`. The object of a fruit keeps its id in `spe`.

use nethacked_data::{ItemClass, ItemKindId as K, ObjIdx};
use nethacked_i18n::grammar::{makesingular, KnownFruits};
use nethacked_i18n::objnam::{fruitname, FruitView};
use serde::{Deserialize, Serialize};

use crate::naming::mungspaces;
use crate::wish::name_to_mon;
use crate::world::SimulationWorld;

/// C `svp.pl_fruit`'s default, the name of the slime mold.
pub const DEFAULT_FRUIT: &str = "slime mold";

/// C `PL_FSIZ` (global.h): the name of a fruit is shorter.
const PL_FSIZ: usize = 32;

/// C `struct fruit` (objclass.h).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fruit {
    pub fid: i8,
    pub name: String,
}

/// The list of fruits and what C keeps beside it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fruits {
    /// C `gf.ffruit`, the newest first.
    pub list: Vec<Fruit>,
    /// C `context.current_fruit`.
    pub current: i8,
    /// C `flags.made_fruit`: a fruit of the current id exists.
    pub made: bool,
    /// C `svp.pl_fruit`, what the hero calls her fruit.
    pub pl_fruit: String,
}

impl Default for Fruits {
    /// What C `initoptions_finish` leaves without a chosen fruit: the slime
    /// mold alone.
    // C: options.c initoptions_finish, fruitadd
    fn default() -> Self {
        let mut fruits = Fruits {
            list: Vec::new(),
            current: 0,
            made: false,
            pl_fruit: DEFAULT_FRUIT.to_string(),
        };
        fruits.current = fruits.insert(DEFAULT_FRUIT);
        fruits
    }
}

/// The first `PL_FSIZ - 1` characters of `src` up to a comma. C counts bytes.
// C: options.c nmcpy
fn nmcpy(src: &str) -> String {
    src.split(',')
        .next()
        .map_or(String::new(), |src| src.chars().take(PL_FSIZ - 1).collect())
}

/// `name` with "." for each control character. C's tty also makes "_" of a
/// letter past ASCII where the terminal cannot show it; the engine's
/// interfaces show all.
// C: bones.c sanitize_name
pub(crate) fn sanitize_name(name: &str) -> String {
    let shown = |c: char| if c.is_control() { '.' } else { c };
    name.chars().map(shown).collect()
}

/// The fruit's name in what the player typed.
// C: options.c optfn_fruit
fn typed_fruit(typed: &str) -> String {
    let name = sanitize_name(&nmcpy(&mungspaces(typed)));
    match name.is_empty() {
        true => DEFAULT_FRUIT.to_string(),
        false => name,
    }
}

/// The singular of `pl_fruit`, "candied" where it could be taken for another
/// food; `foods` are the names of the foods that are known.
// C: part of `fruitadd` (options.c)
fn added_name(pl_fruit: &str, foods: &[String]) -> String {
    let name = nmcpy(&makesingular(pl_fruit));
    let of_size = &name[globpfx(&name)..];
    match foods.iter().any(|food| *food == name || food == of_size) || reads_as_food(&name) {
        true => nmcpy(&format!("candied {name}")),
        false => name,
    }
}

/// The name a new game makes of the typed text: what the choice screen shows.
// C: options.c optfn_fruit, initoptions_finish; no food's name is known yet
pub fn new_game_fruit(typed: &str) -> String {
    added_name(&typed_fruit(typed), &[])
}

impl Fruits {
    /// C `fruit_from_indx`.
    // C: objnam.c fruit_from_indx
    pub fn from_indx(&self, indx: i8) -> Option<&Fruit> {
        self.list.iter().find(|f| f.fid == indx)
    }

    /// The fruit that `fname` names, one or many, the case counted; unless
    /// `exact`, also the longest that `fname` starts with.
    // C: objnam.c fruit_from_name
    pub fn from_name(&self, fname: &str, exact: bool) -> Option<&Fruit> {
        let list = || self.list.iter();
        if let Some(f) = list().find(|f| f.name == fname) {
            return Some(f);
        }
        let starts = |f: &&Fruit| {
            let rest = fname.strip_prefix(&f.name);
            rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
        };
        let prefix = list().filter(|f| !exact && starts(f));
        if let Some(f) = longest(prefix) {
            return Some(f);
        }
        let singular = makesingular(fname);
        if let Some(f) = list().find(|f| f.name == singular) {
            return Some(f);
        }
        // the first words of a plural, cut past the length of the fruit's name
        let starts_plural = |f: &&Fruit| {
            let rest = fname.as_bytes().get(f.name.len()..);
            let space = rest.and_then(|rest| rest.iter().position(|b| *b == b' '));
            space.is_some_and(|at| makesingular(&fname[..f.name.len() + at]) == f.name)
        };
        longest(list().filter(|f| !exact && starts_plural(f)))
    }

    /// C `fruitname(juice)` of the hero's fruit.
    pub fn name(&self, juice: bool) -> String {
        fruitname(&self.pl_fruit, juice)
    }

    fn highest_fid(&self) -> i8 {
        self.list.iter().map(|f| f.fid).max().unwrap_or(0)
    }

    /// A new fruit at the head of the list, by its new id.
    // C: part of `fruitadd` (options.c)
    fn insert(&mut self, name: &str) -> i8 {
        let fid = self.highest_fid() + 1;
        let name = name.to_string();
        self.list.insert(0, Fruit { fid, name });
        fid
    }

    /// Sorts the list by id, rising with `forward`, else falling.
    // C: objnam.c reorder_fruit
    pub fn reorder_fruit(&mut self, forward: bool) {
        self.list.sort_by_key(|f| f.fid);
        if !forward {
            self.list.reverse();
        }
    }
}

/// The first of the longest names.
fn longest<'a>(fruits: impl Iterator<Item = &'a Fruit>) -> Option<&'a Fruit> {
    fruits.reduce(|best, f| match f.name.len() > best.name.len() {
        true => f,
        false => best,
    })
}

/// How many letters of a glob's size `name` starts with.
// C: part of `fruitadd` (options.c)
fn globpfx(name: &str) -> usize {
    let sizes = ["small ", "large ", "medium ", "very large "];
    // typed: options.c:8198
    let size = sizes.iter().find(|size| name.starts_with(**size));
    size.map_or(0, |size| size.len())
}

/// Whether the fruit `name` could be taken for an object the game names so
/// itself, but for the names of its foods.
// C: part of `fruitadd` (options.c)
fn reads_as_food(name: &str) -> bool {
    let is_mon = |s: &str| name_to_mon(s.as_bytes(), &mut None).is_some();
    let digits = name.trim_start_matches(|c: char| c.is_ascii_digit());
    let numeric = digits.is_empty() || digits.starts_with(|c: char| c.is_ascii_whitespace());
    let states = ["cursed ", "uncursed ", "blessed ", "partly eaten "];
    let tin = name.strip_prefix("tin of ");
    // C compares the player's words
    numeric
        // typed: options.c:8224-8231
        || states.iter().any(|state| name.starts_with(state))
        || tin.is_some_and(|of| of == "spinach" || is_mon(of)) // typed: the same
        || name == "empty tin"
        // typed: options.c:8232
        || &name[globpfx(name)..] == "glob"
        // typed: options.c:8234
        || ((name.ends_with(" corpse") || name.ends_with(" egg")) && is_mon(name))
}

impl SimulationWorld {
    /// C: a new fruit takes `context.current_fruit`, and the list may no
    /// longer drop it.
    // C: mkobj.c mksobj, makemon.c set_mimic_sym
    pub(crate) fn current_fruit_made(&mut self) -> i8 {
        self.progress.history.fruits.made = true;
        self.progress.history.fruits.current
    }

    /// The fruit of a new game, before anything is made: what the player
    /// typed, or the slime mold.
    // C: options.c optfn_fruit, initoptions_finish
    pub(crate) fn first_fruit(&mut self, typed: &str) {
        let fruits = &mut self.progress.history.fruits;
        fruits.list.clear();
        fruits.pl_fruit = typed_fruit(typed);
        // the classes of objects are not set up yet, so no food's name is known
        self.name_own_fruit(None, &[]);
    }

    /// The hero's fruit gets another name during the game. It replaces the
    /// last one while none of that was made.
    // C: options.c optfn_fruit
    /// Gives what C says of it.
    pub(crate) fn change_fruit(&mut self, typed: &str) -> Option<String> {
        let op = mungspaces(typed);
        let fruits = &mut self.progress.history.fruits;
        let mut forig = None;
        if fruits.from_name(&op, false).is_none() {
            if !fruits.made {
                forig = fruits.from_name(&fruits.pl_fruit, false).map(|f| f.fid);
            }
            if forig.is_none() && fruits.highest_fid() >= 100 {
                return Some("Doing that so many times isn't very fruitful.".into());
            }
        }
        fruits.pl_fruit = typed_fruit(&op);
        let of_food = ObjIdx::all().filter(|&i| self.objects.row(i).class == ItemClass::Food);
        let foods: Vec<String> = of_food.filter_map(|i| self.name_in_play(i)).collect();
        self.name_own_fruit(forig, &foods);
        let name = &self.progress.history.fruits.pl_fruit;
        Some(format!("Fruit is now \"{name}\"."))
    }

    /// C `OBJ_NAME(objects[i])` while a game runs: the slime mold's row is
    /// named "fruit".
    // C: options.c initoptions_finish
    pub(crate) fn name_in_play(&self, i: ObjIdx) -> Option<String> {
        match i == K::SLIME_MOLD.obj_index() {
            true => Some("fruit".into()),
            false => self.type_view(i).actual,
        }
    }

    /// C `fruitadd(svp.pl_fruit, replace)`: `pl_fruit` becomes the current
    /// fruit, "candied" where it could be taken for another food.
    // C: options.c fruitadd
    fn name_own_fruit(&mut self, replace: Option<i8>, foods: &[String]) {
        let fruits = &mut self.progress.history.fruits;
        let name = added_name(&fruits.pl_fruit, foods);
        fruits.pl_fruit.clone_from(&name);
        fruits.made = false;
        let replaced = fruits.list.iter_mut().find(|f| Some(f.fid) == replace);
        if let Some(f) = replaced {
            f.name = name;
            fruits.current = f.fid;
        } else if let Some(fid) = self.fruit_id(&name) {
            self.progress.history.fruits.current = fid;
        } else {
            self.rnd(127); // `current` remains as is
        }
    }

    /// C `fruitadd(str, NULL)` of a name that is not the hero's own, an orc
    /// gang's or a bones level's: the id for the object's `spe`.
    // C: options.c fruitadd
    pub(crate) fn fruitadd(&mut self, name: &str) -> i8 {
        let cut: String = name.chars().take(PL_FSIZ - 1).collect();
        self.progress.history.fruits.made = true;
        let fid = self.fruit_id(&sanitize_name(&cut));
        fid.unwrap_or_else(|| self.rnd(127) as i8)
    }

    /// The id of the fruit `name`, new if none has the name; `None` when the
    /// list is full and C takes a random one.
    // C: part of `fruitadd` (options.c)
    fn fruit_id(&mut self, name: &str) -> Option<i8> {
        let fruits = &mut self.progress.history.fruits;
        if let Some(f) = fruits.from_name(name, false) {
            return Some(f.fid);
        }
        (fruits.highest_fid() < i8::MAX).then(|| fruits.insert(name))
    }

    /// The fruits for `the`, while the guard lives.
    // C: part of `the` (objnam.c)
    pub(crate) fn known_fruits(&self) -> KnownFruits {
        let list = &self.progress.history.fruits.list;
        // `the` asks only for a capitalized name
        let capital = |f: &&Fruit| {
            f.name
                .bytes()
                .next()
                .is_some_and(|b| b.is_ascii_uppercase())
        };
        let common = |f: &&Fruit| self.named_as_artifact(&f.name) != Some(false);
        let known = list.iter().filter(capital).filter(common);
        KnownFruits::new(known.map(|f| f.name.clone()).collect())
    }

    /// Whether `name` is an artifact's, letter for letter but for the case,
    /// and then whether that one's own name starts with "the".
    // C: artifact.c artifact_name
    fn named_as_artifact(&self, name: &str) -> Option<bool> {
        let bare = |name: &str| {
            let name = name.to_ascii_lowercase();
            name.strip_prefix("the ")
                .map_or((name.clone(), false), |rest| (rest.into(), true))
        };
        let name = bare(name).0;
        let mut artifacts = self.ruleset.artifacts.iter();
        artifacts.find_map(|a| {
            let (aname, the) = bare(&self.artiname(a));
            (aname == name).then_some(the)
        })
    }

    /// The fruit of id `spe`, as an object's name has it.
    pub(crate) fn fruit_of_spe(&self, spe: i8) -> Option<FruitView> {
        let name = self.progress.history.fruits.from_indx(spe)?.name.clone();
        let artifact = self.named_as_artifact(&name);
        Some(FruitView { name, artifact })
    }
}
