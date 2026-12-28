//! `Deaf` on the status line (C `botl.c do_statusline2`, `condtests`).

use nethacked_agent::AgentSession;
use nethacked_types::Locale;

// C: botl.c do_statusline2 (`if (Deaf)`, after `Blind`)
#[test]
fn a_deaf_hero_is_told_so_in_both_languages() {
    let mut s = AgentSession::new(42).unwrap();
    assert!(!s.status().conditions.iter().any(|c| c == "Deaf"));
    s.world_mut().progress.history.roleplay.deaf = true;
    assert_eq!(s.status().conditions, ["Deaf"]);
    assert!(s.status_lines(80, false, false)[1].contains(" Deaf"));
    s.world_mut().locale = Locale::Uk;
    assert!(s.status_lines(80, false, false)[1].contains(" Глухий"));
}
