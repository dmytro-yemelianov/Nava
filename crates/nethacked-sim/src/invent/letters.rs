//! The inventory letters (C `invent.c`): `assigninvlet`, `inv_cnt` and the
//! letter an object shows.

use nethacked_arena::ItemId;
use nethacked_core::ActionAst;
use nethacked_types::ItemClass;

use crate::world::SimulationWorld;

/// C `NOINVSYM`: the letter of an object when all 52 are in use.
pub(crate) const NOINVSYM: char = '#';
/// C `GOLD_SYM`.
pub(crate) const GOLD_SYM: char = '$';
/// C `invlet_basic`: the letters a-z and A-Z.
pub const INVLET_BASIC: usize = 52;

/// C's inventory letters by index: `a`-`z`, `A`-`Z`, then `#`.
fn letter(index: usize) -> char {
    match index {
        0..=25 => (b'a' + index as u8) as char,
        26..=51 => (b'A' + (index - 26) as u8) as char,
        _ => NOINVSYM,
    }
}

/// The index of a basic letter, the inverse of [`letter`].
fn index(letter: char) -> Option<usize> {
    match letter {
        'a'..='z' => Some(letter as usize - 'a' as usize),
        'A'..='Z' => Some(letter as usize - 'A' as usize + 26),
        _ => None,
    }
}

impl SimulationWorld {
    /// The letter that the hero reads on `id`. With the option `fixinv` off
    /// C letters the pack anew before it shows a letter (`obj_to_let`,
    /// `display_pickinv`, `getobj`), so it is the one of its place.
    // C: invent.c obj_to_let
    pub fn inv_letter(&self, id: ItemId) -> char {
        let coin = |id: &ItemId| self.arena.items[*id].class == ItemClass::Coin;
        if self.options.fixinv || !self.arena.items.contains_key(id) || coin(&id) {
            return self.kept_letter(id);
        }
        let pack = self.invent().into_iter().filter(|id| !coin(id));
        match pack.into_iter().position(|carried| carried == id) {
            Some(place) => letter(place),
            None => self.kept_letter(id),
        }
    }

    /// C `obj->invlet`: the letter of `id`, or, while the object has none, the
    /// letter of its position in [`Self::invent`] (`#` when it is not carried
    /// or past the 52 letters).
    pub(super) fn kept_letter(&self, id: ItemId) -> char {
        match self.arena.items.get(id).map(|item| item.obj.invlet) {
            Some(letter) if letter != '\0' => letter,
            _ => self
                .invent()
                .iter()
                .position(|carried| *carried == id)
                .map_or(NOINVSYM, letter),
        }
    }

    /// `if (!flags.invlet_constant) reassign();`: with the option `fixinv`
    /// off, gold goes to the head of the pack as `$` and the rest take the
    /// letters in their order. A client may call it outside the log of the actions, when a
    /// question is given up: every command that shows, reads or gives a letter makes them again
    /// from the same order.
    // C: invent.c reassign
    pub fn reassign_loose(&mut self) {
        if self.options.fixinv {
            return;
        }
        let mut chain = self.invent();
        let coin = |id: &ItemId| self.arena.items[*id].class == ItemClass::Coin;
        let gold = chain.iter().position(coin).map(|at| chain.remove(at));
        for (i, id) in chain.iter().enumerate() {
            self.arena.items[*id].obj.invlet = letter(i);
        }
        self.lastinvnr = chain.len().min(INVLET_BASIC - 1) as u8;
        if let Some(gold) = gold {
            self.arena.items[gold].obj.invlet = GOLD_SYM;
            chain.insert(0, gold);
        }
        self.carry.invent_chain = chain;
    }

    /// [`Self::reassign_loose`] before a command that asks for an object of the pack:
    /// `action` names the answer.
    // C: part of `getobj` (invent.c)
    pub(crate) fn reassign_for(&mut self, action: &ActionAst) {
        use ActionAst as A;
        let asks = match action {
            A::Quaff(item) => item.is_some(),
            A::Drop(_) | A::DropCount { .. } | A::Throw { .. } | A::FireRefill { .. } => true,
            A::Wield(_) | A::WieldHands | A::WieldCount { .. } => true,
            A::Quiver(_) | A::QuiverEmpty | A::QuiverCount { .. } => true,
            A::Wear(_) | A::PutOn { .. } | A::Remove(_) | A::TakeOff(_) => true,
            A::Eat(_) | A::Read(_) | A::Apply(_) | A::Rub(_) | A::Dip { .. } => true,
            A::ZapSelectedWand { .. } | A::BreakWand(_) | A::EngraveWith { .. } => true,
            A::Invoke(_) | A::Sacrifice(_) | A::EngraveAsk(Some(_)) => true,
            A::NameItem { .. } | A::CallType { .. } => true,
            _ => false,
        };
        if asks {
            self.reassign_loose();
        }
    }

    /// Where the new object `obj` of the pack stands: by its letter, or at the
    /// end with the option `fixinv` off.
    // C: part of `addinv_core0` (invent.c)
    pub(super) fn chain_new(&mut self, obj: ItemId) {
        self.carry.invent_chain.retain(|id| *id != obj);
        let mut chain = match self.options.fixinv {
            true => Vec::new(), // reorder_invent
            false => self.invent(),
        };
        if !self.options.fixinv {
            chain.retain(|id| *id != obj);
            chain.push(obj);
        }
        self.carry.invent_chain = chain;
    }

    /// Gives `otmp` its letter: its old one while no other carried object has
    /// it, else the next free one after the last letter given, else `#`. Gold
    /// is `$`.
    // C: invent.c assigninvlet
    pub fn assigninvlet(&mut self, otmp: ItemId) {
        // there should be at most one of these in inventory...
        if self.arena.items[otmp].class == ItemClass::Coin {
            self.arena.items[otmp].obj.invlet = GOLD_SYM;
            return;
        }
        let mut inuse = [false; INVLET_BASIC];
        for obj in self.invent().into_iter().filter(|obj| *obj != otmp) {
            let i = self.kept_letter(obj);
            if let Some(i) = index(i) {
                inuse[i] = true;
            }
            if i == self.arena.items[otmp].obj.invlet {
                self.arena.items[otmp].obj.invlet = '\0';
            }
        }
        if index(self.arena.items[otmp].obj.invlet).is_some() {
            return;
        }
        // from the one after the last letter given, around to that one
        let last = usize::from(self.lastinvnr) % INVLET_BASIC;
        let next = (1..=INVLET_BASIC).map(|step| (last + step) % INVLET_BASIC);
        let i = next.clone().find(|&i| !inuse[i]).unwrap_or(last);
        self.arena.items[otmp].obj.invlet = if inuse[i] { NOINVSYM } else { letter(i) };
        self.lastinvnr = i as u8;
    }

    /// C `inv_cnt(incl_gold)`: how many objects the hero carries.
    // C: hack.c inv_cnt
    pub(crate) fn inv_cnt(&self, incl_gold: bool) -> usize {
        let gold = |id: &ItemId| self.arena.items[*id].class == ItemClass::Coin;
        let pack = self.invent();
        pack.iter().filter(|id| incl_gold || !gold(id)).count()
    }
}
