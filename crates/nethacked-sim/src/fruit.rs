//! The fruits: C `gf.ffruit`, `context.current_fruit`, `flags.made_fruit` and
//! `svp.pl_fruit`. The object of a fruit keeps its id in `spe`.

use nethacked_i18n::objnam::fruitname;
use serde::{Deserialize, Serialize};

use crate::world::SimulationWorld;

/// C `svp.pl_fruit`'s default, the name of the slime mold.
pub const DEFAULT_FRUIT: &str = "slime mold";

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
        let pl_fruit = DEFAULT_FRUIT.to_string();
        Fruits {
            list: vec![Fruit {
                fid: 1,
                name: pl_fruit.clone(),
            }],
            current: 1,
            made: false,
            pl_fruit,
        }
    }
}

impl Fruits {
    /// C `fruit_from_indx`.
    // C: objnam.c fruit_from_indx
    pub fn from_indx(&self, indx: i8) -> Option<&Fruit> {
        self.list.iter().find(|f| f.fid == indx)
    }

    /// The exact match, which compares the case.
    // C: part of `fruit_from_name` (objnam.c)
    pub fn from_name(&self, name: &str) -> Option<&Fruit> {
        self.list.iter().find(|f| f.name == name)
    }

    /// C `fruitname(juice)` of the hero's fruit.
    pub fn name(&self, juice: bool) -> String {
        fruitname(&self.pl_fruit, juice)
    }
}

impl SimulationWorld {
    /// C: a new fruit takes `context.current_fruit`, and the list may no
    /// longer drop it.
    // C: mkobj.c mksobj, makemon.c set_mimic_sym
    pub(crate) fn current_fruit_made(&mut self) -> i8 {
        self.progress.history.fruits.made = true;
        self.progress.history.fruits.current
    }

    /// The list by fruit id, rising with `forward`, else falling.
    // not modelled: reorder_fruit, the sort (M8)
    pub fn reorder_fruit(&mut self, _forward: bool) {
        self.entered_stub("reorder_fruit");
    }

    /// The name of the fruit of id `spe`.
    pub(crate) fn fruit_of_spe(&self, spe: i8) -> Option<String> {
        let fruit = self.progress.history.fruits.from_indx(spe)?;
        Some(fruit.name.clone())
    }
}
