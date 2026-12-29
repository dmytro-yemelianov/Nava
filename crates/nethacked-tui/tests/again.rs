//! A count and `^A` for a command whose prompts the session asks, in the real terminal.

#![cfg(unix)]

mod pty;

use pty::{test_dir, Client, Hup};

const ARGS: [&str; 6] = ["--seed", "1", "--dev", "-X", "-u", "Nils-Val-Hum-Fem-Neu"];

// C: allmain.c moveloop_core, cmd.c do_repeat
#[test]
fn a_counted_drop_asks_again_and_ctrl_a_repeats_the_gold() {
    let dir = test_dir("again", Hup::Default);
    let Some(mut c) = Client::start(&dir, Hup::Default, &ARGS) else {
        return;
    };
    c.past_book();
    c.wait_for("--More--");
    c.send("  ");
    c.wait_for("do a tutorial");
    c.send("n");
    c.clear();
    c.send("$");
    c.wait_for("wallet");
    // no Space here: it is a command of its own, bound to nothing, and `^A` would have
    // nothing left (C cmd.c rhack)
    c.clear();
    c.send("\x01");
    c.wait_for("wallet");
    c.clear();
    c.send("2d");
    c.wait_for("want to drop");
    c.clear();
    c.send("b");
    c.wait_for("You drop");
    c.send(" ");
    c.wait_for("want to drop");
    c.send("\x1b");
}
