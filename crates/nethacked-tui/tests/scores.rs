//! `-s` lists the record's scores and starts no game.

#![cfg(unix)]

use std::process::Command;

// C: topten.c prscore
#[test]
fn scores_are_printed_without_a_game() {
    let dir = std::env::temp_dir().join(format!("nethacked-scores-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("nethacked")).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_nethacked"))
        .args(["-s", "Nobody"])
        .env("XDG_DATA_HOME", &dir)
        .env("HOME", &dir)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(out.status.success(), "{text}");
    assert!(text.contains("Nobody"), "{text}");
}
