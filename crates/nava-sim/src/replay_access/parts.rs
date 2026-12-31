//! Of the parts of a world.

use crate::calendar::Clock;
use crate::object_timers::ObjectTimer;
use crate::object_timers::ObjectTimerQueue;
use crate::question::ItemsQuestion;
use crate::question::MagicQuestion;
use crate::question::QuestionView;
use crate::world::KillerFormat;

open! {
    ClockAccess for Clock {
        fn starting(now: i64) -> Self;
    }
}

open! {
    KillerAccess for KillerFormat {
        fn from_c(format: i32) -> Self;
    }
}

open! {
    TimersAccess for ObjectTimerQueue {
        fn insert(self: &mut Self, timer: ObjectTimer);
    }
}

open! {
    ItemsViewAccess for ItemsQuestion {
        fn view(self: &Self) -> QuestionView;
    }
}

open! {
    MagicViewAccess for MagicQuestion {
        fn view(self: &Self) -> QuestionView;
    }
}
