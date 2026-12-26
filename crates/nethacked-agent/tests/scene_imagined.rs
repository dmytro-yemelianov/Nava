//! A hallucinating hero's frame: the first-person view and the map draw one
//! imagined glyph for a square.

use nethacked_agent::scene::SceneTracker;
use nethacked_agent::AgentSession;
use nethacked_arena::ItemLocation;
use nethacked_data::{create_item_record, ItemKindId as K};
use nethacked_sim::ActionAst;
use nethacked_types::{Buc, Coord, Tile};

const STAGE: &str = r#"{"monsters":[
    {"name":"newt","dx":2,"dy":0,"peaceful":true,"sleeping":true},
    {"name":"jackal","dx":-2,"dy":0,"peaceful":true,"sleeping":true}]}"#;

/// Things on the floor beside her, lit and in sight.
fn lay(s: &mut AgentSession) {
    let w = s.world_mut();
    let hero = w.hero_coord();
    let near = |d: isize, o: usize| (o as isize + d) as usize;
    for (dx, dy) in (-2..=2).flat_map(|dx| (-1..=1).map(move |dy| (dx, dy))) {
        let at = Coord::new(near(dx, hero.x), near(dy, hero.y)).unwrap();
        w.level.set_tile(at, Tile::Room);
    }
    for (kind, dx, dy) in [
        (K::APPLE, 1, 0),
        (K::LARGE_BOX, 1, 1),
        (K::GOLD_PIECE, 0, 1),
    ] {
        let at = Coord::new(hero.x + dx, hero.y + dy).unwrap();
        let item = create_item_record(kind, ItemLocation::Floor(at), Buc::Uncursed);
        w.arena.spawn_item(item);
    }
}

#[test]
fn the_view_and_the_map_imagine_one_glyph_for_a_square() {
    let mut compared = 0;
    for seed in 1..6 {
        let mut s = AgentSession::new(seed).unwrap();
        s.set_dev(true);
        lay(&mut s);
        s.stage(STAGE).unwrap();
        s.world_mut().hero.afflictions.transient.hallucinating = 100;
        s.step(ActionAst::Wait).unwrap();
        assert!(s.world().hallucination());
        s.world_mut().update_memory(); // the frame as the map is redrawn
        let scene = SceneTracker::new().translate_session(&s, &[], &[]);
        let screen = s.screen();
        let hero = s.world().hero_coord();
        for (at, _) in s.world().level.shown.iter() {
            let Coord { x, y } = *at;
            if *at == hero {
                continue;
            }
            let map = &screen.rows[y][x];
            let creature = scene
                .creatures
                .iter()
                .find(|c| (c.at.x as usize, c.at.y as usize) == (x, y));
            let look = creature.and_then(|c| c.look.clone()).or_else(|| {
                let cell = scene.cell(nethacked_scene::Pos::new(x as u16, y as u16))?;
                cell.objects.as_ref().map(|o| o.top.clone())
            });
            let Some(look) = look else { continue };
            assert_eq!(
                (look.ch, look.color),
                (map.ch, map.color),
                "seed {seed} at {x},{y}: {}",
                look.key
            );
            compared += 1;
        }
    }
    assert!(compared > 10, "{compared}");
}
