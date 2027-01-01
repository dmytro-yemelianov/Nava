//! The parts that need no window.

use crate::feed::{successor, Choice, Told};
use crate::frame::{told, Frame};
use crate::paint::{wrapped, Area, Paint};
use crate::playback::Playback;
use crate::show::{Show, Wish};
use crate::{art, board, parse, Args};
use nava_mcp::Call;
use nava_types::Locale;
use std::path::PathBuf;

fn call(name: &str, count: Option<u32>, answers: &[Option<&str>]) -> Call {
    let answers = answers.iter().map(|a| a.map(str::to_string)).collect();
    let name = name.to_string();
    Call {
        name,
        count,
        answers,
        why: None,
    }
}

fn played(reasons: &[Option<&str>], live: bool) -> Playback {
    let mut play = Playback::new(live);
    for (n, why) in reasons.iter().enumerate() {
        play.push(Frame::bare(n as u64, *why));
    }
    play
}

#[test]
fn a_call_is_told_with_its_count_and_answers() {
    assert_eq!(told(&call("search", Some(10), &[])), "search x10");
    assert_eq!(
        told(&call("throw", None, &[Some("a"), None])),
        "throw: a, Esc"
    );
}

#[test]
fn lines_break_at_spaces_and_long_words_anywhere() {
    assert_eq!(wrapped("one two three", 7), ["one two", "three"]);
    assert_eq!(wrapped("абвгґде", 3), ["абв", "гґд", "е"]);
    assert_eq!(wrapped("", 5), [""]);
}

#[test]
fn a_moment_with_a_reason_stays_longer() {
    let mut play = played(&[Some("because"), None, None], false);
    play.tick(1000);
    assert_eq!(play.at(), 0);
    play.tick(1000);
    assert_eq!(play.at(), 1);
    play.tick(460);
    assert_eq!(play.at(), 2);
    assert_eq!(play.next_in(), None, "nothing more came");
}

#[test]
fn a_live_game_opens_at_its_end_and_goes_on() {
    let mut play = played(&[None; 5], true);
    play.caught_up();
    assert_eq!((play.at(), play.is_live()), (4, true));
    play.push(Frame::bare(5, None));
    assert_eq!(play.at(), 4, "a new moment waits for its time");
    play.tick(500);
    assert_eq!(play.at(), 5);
    play.step(-2);
    assert_eq!((play.at(), play.playing()), (3, false));
    play.tick(10_000);
    assert_eq!(play.at(), 3);
    play.toggle();
    assert!(play.playing() && !play.is_live());
    play.go_live();
    assert_eq!((play.at(), play.is_live()), (5, true));
}

#[test]
fn a_window_far_behind_a_live_game_leaps_to_it() {
    let mut play = played(&[None], true);
    play.caught_up();
    for n in 1..100 {
        play.push(Frame::bare(n, None));
    }
    play.tick(500);
    assert_eq!(play.at(), 99);
}

#[test]
fn the_reasons_are_gone_through_both_ways() {
    let mut play = played(&[None, Some("a"), None, Some("b")], false);
    play.seek_reason(false);
    play.seek_reason(false);
    assert_eq!(play.at(), 3);
    play.seek_reason(false);
    assert_eq!(play.at(), 3, "no later one");
    play.seek_reason(true);
    assert_eq!(play.at(), 1);
}

#[test]
fn a_click_on_the_line_finds_its_moment() {
    let line = Area {
        x: 8,
        y: 0,
        w: 101,
        h: 10,
    };
    let at = |x| board::moment_at(line, x, 50);
    assert_eq!((at(0), at(8), at(58), at(108), at(900)), (0, 0, 25, 50, 50));
}

#[test]
fn drawing_over_the_edge_is_cut_off() {
    let mut paint = Paint::new(20, 20);
    paint.text(-5, 15, "Їжак", 7, 2);
    let area = Area {
        x: -5,
        y: -5,
        w: 100,
        h: 7,
    };
    paint.rect(area, 9);
    assert_eq!(paint.pixels.iter().filter(|p| **p == 9).count(), 40);
}

#[test]
fn arguments_are_read() {
    let args = |text: &str| parse(&text.split(' ').map(str::to_string).collect::<Vec<_>>());
    let read = args("game.record --lang uk --shot a.png --size 960x540 --at 3").unwrap();
    assert_eq!((read.at, read.size), (Some(3), Some((960, 540))));
    assert_eq!(read.game.as_deref(), Some("game.record"));
    assert!(args("a b").is_err());
    assert!(args("--size 0x9").is_err());
    assert!(args("--lang fr").is_err());
    assert!(
        args("--shot game.record").is_err(),
        "it would be overwritten"
    );
    assert_eq!(parse(&[]), Ok(Args::default()));
}

#[test]
fn a_game_played_beside_the_shown_one_does_not_take_the_window() {
    let files = |names: &[&str]| names.iter().map(PathBuf::from).collect::<Vec<_>>();
    let now = Choice {
        file: "a".into(),
        known: files(&["a", "b"]),
    };
    let next = |all: &[&str], idle| successor(&now, &files(all), idle).cloned();
    assert_eq!(next(&["b", "a"], false), None, "a is still played");
    assert_eq!(next(&["b", "a"], true), Some("b".into()));
    assert_eq!(next(&["a", "b"], true), None);
    assert_eq!(next(&["b", "new", "a"], false), Some("new".into()));
}

fn begin(show: &mut Show, turns: std::ops::Range<u64>) {
    let (locale, live) = (Locale::En, true);
    show.hear(Told::Begin { locale, live });
    for turn in turns {
        show.hear(Told::Frame(Box::new(Frame::bare(turn, None))));
    }
    show.hear(Told::Caught);
}

#[test]
fn the_end_of_a_game_is_seen_before_the_next_begins() {
    let mut show = Show::new(art::load().unwrap(), None);
    begin(&mut show, 0..1);
    for turn in 1..4 {
        show.hear(Told::Frame(Box::new(Frame::bare(turn, None))));
    }
    begin(&mut show, 0..2);
    begin(&mut show, 0..3);
    for at in 1..4 {
        show.tick(500);
        assert_eq!((show.playback.at(), show.playback.last()), (at, 3));
    }
    assert_eq!(show.next_in(), Some(4000));
    show.wish(Wish::Toggle);
    show.tick(60_000);
    assert_eq!(show.playback.last(), 3, "the viewer has stopped");
    show.wish(Wish::Toggle);
    show.tick(4000);
    assert_eq!(show.playback.last(), 1);
    show.wish(Wish::Live);
    assert_eq!((show.playback.last(), show.playback.is_live()), (2, true));
}
