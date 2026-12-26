use nethacked_types::ConductTracker;

pub fn record_read(tracker: &mut ConductTracker) {
    tracker.literate += 1;
}

pub fn record_wish(tracker: &mut ConductTracker) {
    tracker.wishes += 1;
}

pub fn record_polypile(tracker: &mut ConductTracker) {
    tracker.polypiles += 1;
}
