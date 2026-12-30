//! What `nethacked-replay` calls of the engine that is private: public ways to it, and no
//! item outside this module is more visible for them (feature `oracle`, tests only).

/// A public trait of private functions of `ty`, each under its own name: a caller outside
/// the engine does not see the private one, and gets the trait's.
macro_rules! open {
    ($(#[$doc:meta])* $name:ident for $ty:ty {
        $(fn $f:ident($s:ident: $first:ty $(, $a:ident: $t:ty)*) $(-> $r:ty)?;)*
    }) => {
        $(#[$doc])*
        pub trait $name {
            $(fn $f($s: $first $(, $a: $t)*) $(-> $r)?;)*
        }
        impl $name for $ty {
            $(fn $f($s: $first $(, $a: $t)*) $(-> $r)? {
                <$ty>::$f($s $(, $a)*)
            })*
        }
    };
}

mod choice;
mod items;
mod moves;
mod parts;
mod world;

pub use choice::ChoiceAccess;
pub use items::*;
pub use moves::{JumpAccess, MoveAccess};
pub use parts::{ClockAccess, ItemsViewAccess, KillerAccess, MagicViewAccess, TimersAccess};
pub use world::{WorldAccess, WornAccess};
