//! The generational handles of the arena.

use slotmap::new_key_type;

new_key_type! {
    /// Safe, generational handle for an Item.
    pub struct ItemId;
    /// Safe, generational handle for an Actor (Hero or Monster).
    pub struct ActorId;
    /// Safe, generational handle for a Dungeon Level.
    pub struct LevelId;
}
