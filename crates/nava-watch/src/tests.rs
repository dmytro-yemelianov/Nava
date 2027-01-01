//! The parts that need no window.

use crate::frame::{told, Frame};
use crate::paint::{wrapped, Area, Paint};
use crate::playback::Playback;
use crate::{board, parse, Args};
use nava_mcp::Call;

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
    assert_eq!(parse(&[]), Ok(Args::default()));
}
