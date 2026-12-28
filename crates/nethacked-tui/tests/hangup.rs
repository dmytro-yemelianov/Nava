//! Finding F76: a closed window or a lost ssh saves the game and ends it, as
//! C's `hangup` / `end_of_input` do. Each test starts the real binary in a
//! pseudo terminal, closes the terminal (the kernel sends SIGHUP and the
//! terminal reads as hung up), and starts the binary again on the same data
//! folder. HOME and XDG_DATA_HOME are a folder of the test: the player's own
//! saves are never touched.

#![cfg(unix)]

mod pty;

use pty::{save_files, saved_turn, test_dir, Client, Hup};
use std::time::Duration;

// a seed whose first turns are quiet: no pet's fight stands before the status line
// Her name's suffixes pick her, so nothing is asked.
const BASE: [&str; 5] = ["--seed", "1", "--dev", "-u", "Nils-Val-Hum-Fem-Neu"];

/// Play to `setup`, close the terminal, check that the client saved and
/// ended, then start again: the save is restored at the same turn, and
/// `after` is on the screen. Returns nothing; panics on a failure.
fn round_trip(name: &str, hup: Hup, extra: &[&str], setup: &str, wait: &str, after: &str) {
    let dir = test_dir(name, hup);
    let mut args = BASE.to_vec();
    args.extend_from_slice(extra);
    let Some(mut first) = Client::start(&dir, hup, &args) else {
        eprintln!("no pseudo terminal: skipped");
        return;
    };
    first.past_legend();
    first.wait_for("Dlvl:1");
    first.send(setup);
    first.wait_for(wait);
    let (code, err) = first.hang_up();
    assert_eq!(code, Some(0), "stderr: {err}");
    let turn = saved_turn(&dir);

    // The next start restores it (the saved game is deleted once read).
    let mut second = Client::start(&dir, hup, &BASE).expect("pty");
    second.wait_for(after);
    assert!(save_files(&dir).is_empty(), "the save is read once");
    // Close again: the same turn is saved, nothing was played.
    let (code, err) = second.hang_up();
    assert_eq!(code, Some(0), "stderr: {err}");
    assert_eq!(saved_turn(&dir), turn);
    let _ = std::fs::remove_dir_all(&dir);
}

fn on_the_map(hup: Hup) {
    round_trip("map", hup, &[], "sss", "T:4", "T:4");
}

fn in_a_menu(hup: Hup) {
    round_trip("menu", hup, &[], "ss", "T:3", "T:3");
    // the menu itself
    let dir = test_dir("menu2", hup);
    let Some(mut c) = Client::start(&dir, hup, &BASE) else {
        return;
    };
    c.past_legend();
    c.wait_for("Dlvl:1");
    c.send("ss");
    c.wait_for("T:3");
    c.send("i");
    c.wait_for("(end)");
    let (code, err) = c.hang_up();
    assert_eq!(code, Some(0), "stderr: {err}");
    assert_eq!(saved_turn(&dir), 3);
    let _ = std::fs::remove_dir_all(&dir);
}

fn in_the_wish_line(hup: Hup) {
    let dir = test_dir("wish", hup);
    let stage = r#"{"question":{"kind":"wish","prompt":"For what do you wish?"}}"#;
    let mut args = BASE.to_vec();
    args.extend(["--stage", stage]);
    let Some(mut c) = Client::start(&dir, hup, &args) else {
        eprintln!("no pseudo terminal: skipped");
        return;
    };
    c.past_book();
    c.wait_for("--More--");
    // the welcome's pages, then `--More--` before the question (C `hooked_tty_getlin`)
    c.send("  ");
    c.wait_for("For what do you wish?");
    c.send("blessed +2 ax");
    let (code, err) = c.hang_up();
    assert_eq!(code, Some(0), "stderr: {err}");
    let turn = saved_turn(&dir);

    // The question stays in the save: the next start asks it first.
    let mut again = Client::start(&dir, hup, &BASE).expect("pty");
    again.wait_for("--More--");
    again.send(" ");
    again.wait_for("For what do you wish?");
    again.send("blessed +2 axe\r");
    again.wait_for("axe");
    let (code, err) = again.hang_up();
    assert_eq!(code, Some(0), "stderr: {err}");
    assert!(saved_turn(&dir) >= turn);
    let _ = std::fs::remove_dir_all(&dir);
}

fn in_character_creation(hup: Hup) {
    let dir = test_dir("chargen", hup);
    let Some(mut c) = Client::start(&dir, hup, &[BASE[0], BASE[1], "-u", "Nils"]) else {
        eprintln!("no pseudo terminal: skipped");
        return;
    };
    c.wait_for("Shall I pick");
    let (code, err) = c.hang_up();
    assert_eq!(code, Some(0), "stderr: {err}");
    assert!(save_files(&dir).is_empty(), "nothing to save before a game");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn hangup_default_on_the_map() {
    on_the_map(Hup::Default);
}

#[test]
fn hangup_ignored_on_the_map() {
    on_the_map(Hup::Ignored);
}

#[test]
fn hangup_default_in_a_menu() {
    in_a_menu(Hup::Default);
}

#[test]
fn hangup_ignored_in_a_menu() {
    in_a_menu(Hup::Ignored);
}

#[test]
fn hangup_default_in_the_wish_line() {
    in_the_wish_line(Hup::Default);
}

#[test]
fn hangup_ignored_in_the_wish_line() {
    in_the_wish_line(Hup::Ignored);
}

#[test]
fn hangup_default_in_character_creation() {
    in_character_creation(Hup::Default);
}

#[test]
fn hangup_ignored_in_character_creation() {
    in_character_creation(Hup::Ignored);
}

#[test]
fn an_idle_client_uses_no_cpu() {
    let dir = test_dir("idle", Hup::Default);
    let Some(mut c) = Client::start(&dir, Hup::Default, &BASE) else {
        eprintln!("no pseudo terminal: skipped");
        return;
    };
    c.past_legend();
    c.wait_for("Dlvl:1");
    let before = c.cpu_seconds();
    std::thread::sleep(Duration::from_secs(2));
    let used = c.cpu_seconds() - before;
    assert!(used < 0.05, "an idle client used {used} s of CPU in 2 s");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_failed_save_says_why_and_ends_with_a_code() {
    let dir = test_dir("nosave", Hup::Ignored);
    let Some(mut c) = Client::start(&dir, Hup::Ignored, &BASE) else {
        eprintln!("no pseudo terminal: skipped");
        return;
    };
    c.past_legend();
    c.wait_for("Dlvl:1");
    // `save` is a file where the save folder should be: the write fails.
    std::fs::create_dir_all(dir.join("nethacked")).unwrap();
    std::fs::write(dir.join("nethacked/save"), b"in the way").unwrap();
    let (code, err) = c.hang_up();
    assert_eq!(code, Some(1), "stderr: {err}");
    assert!(err.contains("not saved"), "stderr: {err}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_failed_save_exits_1_when_stderr_is_the_closed_terminal_too() {
    // T21: a failed save ends with exit 1. With stderr on the terminal that is gone,
    // the message has nowhere to go and must not panic (101).
    let dir = test_dir("nosave-tty", Hup::Ignored);
    let Some(mut c) = Client::start_with(&dir, Hup::Ignored, &BASE, true) else {
        eprintln!("no pseudo terminal: skipped");
        return;
    };
    c.past_legend();
    c.wait_for("Dlvl:1");
    std::fs::create_dir_all(dir.join("nethacked")).unwrap();
    std::fs::write(dir.join("nethacked/save"), b"in the way").unwrap();
    let (code, _) = c.hang_up();
    assert_eq!(code, Some(1));
    let _ = std::fs::remove_dir_all(&dir);
}

// C: getpos.c getpos; hack.c handle_tip
#[test]
fn the_first_cursor_opens_behind_the_tip_of_it() {
    let dir = test_dir("tip", Hup::Default);
    let Some(mut client) = Client::start(&dir, Hup::Default, &BASE) else {
        return;
    };
    client.past_legend();
    client.wait_for("T:1");
    client.send(";");
    client.wait_for("Tip: Farlooking or selecting a map location");
    client.wait_for("and pressing ? will show the key help.");
    client.send(" ");
    client.wait_for("Move cursor to a monster, object or location:");
}
