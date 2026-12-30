//! The bones and the record a host carries from one game to the next, and the MCP tools
//! that carry them.

use nethacked_agent::{AgentSession, BonesChange, HostFiles};
use nethacked_sim::carry_over::{utotype, Goto};
use nethacked_sim::{ActionAst, EndHow, Killer};

const LEVEL: (i16, i16) = (0, 9);

/// She goes to `LEVEL`.
fn arrive(s: &mut AgentSession) {
    s.world_mut().carry.goto = Goto {
        utotype: utotype::DEFERRED,
        utolev: LEVEL,
        ..Goto::default()
    };
    s.step_menu_requested(ActionAst::Wait).unwrap();
}

/// The files of the first of these games whose death on `LEVEL` leaves bones.
fn left() -> HostFiles {
    for seed in 0..60 {
        let mut s = AgentSession::new(seed).unwrap();
        arrive(&mut s);
        s.world_mut()
            .end_game(EndHow::Starving, Killer::by("starvation"));
        let files = s.files();
        if !files.bones.is_empty() {
            return files;
        }
    }
    panic!("no bones in 60 games");
}

/// A later game given the files finds the level once, and its host is told to delete it.
#[test]
fn a_later_game_takes_the_bones_it_was_given() {
    let files = left();
    let (id, file) = files.bones.iter().next().unwrap();
    println!("a bones file of level 9: {} bytes", file.len());
    for seed in 100..200 {
        let mut s = AgentSession::new(seed).unwrap();
        s.give_files(&files);
        assert_eq!(s.bones_changes(), [], "what was given is not told back");
        arrive(&mut s);
        let taken = BonesChange {
            bonesid: id.clone(),
            file: None,
            header: file.lines().next().unwrap().into(),
        };
        if s.bones_changes() == [taken] {
            return;
        }
    }
    panic!("no game found the bones");
}
