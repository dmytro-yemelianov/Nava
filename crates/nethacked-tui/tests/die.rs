//! GR39-9: "Die?" of the explore mode in the real terminal, answered both ways, after a
//! restore, and cut off by a hang-up.

#![cfg(unix)]

mod pty;

use pty::{save_files, test_dir, Client, Hup};
use std::path::Path;

const ARGS: [&str; 6] = ["--seed", "1", "--dev", "-X", "-u", "Nils-Val-Hum-Fem-Neu"];
const WAND: &str = r#"{"items":[{"name":"wand of death","spe":5}]}"#;

/// A new explore game with a wand of death, on the map.
fn armed(dir: &Path) -> Option<Client> {
    let mut args = ARGS.to_vec();
    args.extend(["--stage", WAND]);
    let mut c = Client::start(dir, Hup::Default, &args)?;
    c.past_book();
    c.wait_for("--More--");
    c.send("  ");
    c.wait_for("Dlvl:1");
    Some(c)
}

/// She zaps herself and reads up to the question.
fn zap_self(c: &mut Client) {
    c.send("z");
    c.wait_for("want to zap");
    c.send("f.");
    c.wait_for("--More--");
    c.send(" ");
    c.wait_for("You die.");
    c.send(" ");
    c.wait_for("Die?");
}

fn answer_no(c: &mut Client) {
    c.clear();
    c.send("n");
    c.wait_for("so you don't die.");
    // the game goes on: a turn passes
    c.send(" ");
    c.clear();
    c.send("i");
    c.wait_for("(end)");
    c.send(" ");
}

/// Yes, then `q` leaves the questions of the end and the pages are read.
fn answer_yes(c: &mut Client) {
    c.clear();
    c.send("y");
    for _ in 0..10 {
        c.send("q ");
    }
}

fn record_lines(dir: &Path) -> usize {
    std::fs::read_to_string(dir.join("nethacked/record")).map_or(0, |t| t.lines().count())
}

#[test]
fn die_is_answered_no_and_then_yes() {
    let dir = test_dir("die-both", Hup::Default);
    let Some(mut c) = armed(&dir) else {
        return;
    };
    zap_self(&mut c);
    answer_no(&mut c);
    c.clear();
    zap_self(&mut c);
    answer_yes(&mut c);
    assert_eq!(c.exit_code(), Some(0), "{}", c.screen());
    assert!(save_files(&dir).is_empty(), "a dead hero is not saved");
    let dumps = std::fs::read_dir(dir.join("nethacked")).unwrap();
    assert!(
        dumps.flatten().any(|e| e.file_name() == "dumplog"),
        "{}",
        c.screen()
    );
    // the explore mode is not scored
    assert_eq!(record_lines(&dir), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_hang_up_at_die_says_no_and_the_restored_game_answers_it_too() {
    let dir = test_dir("die-hup", Hup::Default);
    let Some(mut c) = armed(&dir) else {
        return;
    };
    zap_self(&mut c);
    let (code, err) = c.hang_up();
    assert_eq!(code, Some(0), "stderr: {err}");
    assert_eq!(save_files(&dir).len(), 1, "saved, as C's end_of_input does");

    let mut again = Client::start(&dir, Hup::Default, &ARGS).expect("pty");
    restored(&mut again, "n");
    assert!(save_files(&dir).is_empty(), "not kept");
    zap_self(&mut again);
    answer_no(&mut again);
    again.clear();
    zap_self(&mut again);
    answer_yes(&mut again);
    assert_eq!(again.exit_code(), Some(0), "{}", again.screen());
    assert!(save_files(&dir).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

/// GR39-14: the restored explore game says so, and asks about its file.
fn restored(c: &mut Client, keep: &str) {
    c.wait_for("welcome back to NetHack! --More--");
    c.send(" ");
    c.wait_for("non-scoring explore/discovery mode. --More--");
    c.send(" ");
    c.wait_for("keep the save file?");
    c.send(keep);
    // an Escape followed at once by a key is read as Alt and the key
    std::thread::sleep(std::time::Duration::from_millis(200));
    // a turn, so that the answer is done with
    c.clear();
    c.send("s");
    c.wait_for("Dlvl:1");
}

// C: unixmain.c main
#[test]
fn a_restored_explore_game_keeps_its_file_on_yes_only() {
    for (key, files) in [("y", 1), ("n", 0), ("\x1b", 0)] {
        let dir = test_dir("keep", Hup::Default);
        let Some(mut c) = armed(&dir) else {
            return;
        };
        c.send("S");
        c.wait_for("Really save");
        c.send("y");
        assert_eq!(c.exit_code(), Some(0), "{}", c.screen());
        assert_eq!(save_files(&dir).len(), 1);
        let mut again = Client::start(&dir, Hup::Default, &ARGS).expect("pty");
        restored(&mut again, key);
        assert_eq!(save_files(&dir).len(), files, "{key:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
