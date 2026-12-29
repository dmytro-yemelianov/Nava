//! A level's squares as a save and a bones file write them: runs of equal squares, column by
//! column, each `[count, square]`. A square is its variant and values without the names of the
//! fields. `Tile`'s own serde form is public JSON and is another.

use std::fmt;

use nethacked_types::{Alignment, BranchId, DbDir, DbUnder, DoorState, Tile, WallType};
use nethacked_types::{COLNO, ROWNO};
use serde::de::{Error, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

const AREA: usize = COLNO * ROWNO;

/// `Square` and its two conversions, from one list of `Tile`'s variants: a variant that the
/// list lacks does not compile.
macro_rules! squares {
    (plain: $($plain:ident)*; with: $($name:ident($($field:ident: $type:ty),+))*) => {
        #[derive(Serialize, Deserialize)]
        enum Square {
            $($plain,)*
            $($name($($type),+),)*
        }

        fn square(tile: &Tile) -> Square {
            match tile {
                $(Tile::$plain => Square::$plain,)*
                $(Tile::$name { $($field),+ } => Square::$name($($field.clone()),+),)*
            }
        }

        fn tile(square: Square) -> Tile {
            match square {
                $(Square::$plain => Tile::$plain,)*
                $(Square::$name($($field),+) => Tile::$name { $($field),+ },)*
            }
        }
    };
}

squares! {
    plain: Stone Corr Room DrawbridgeWall Moat Pool Lava SecretCorr Water LavaWall IronBars
        Air Cloud;
    with:
        Wall(typ: WallType)
        Door(state: DoorState, trapped: bool)
        SecretDoor(locked: bool, trapped: bool)
        Stairs(up: bool)
        BranchStairs(branch: BranchId, level: usize, up: bool)
        Altar(align: Alignment, shrine: bool, sanctum: bool)
        Drawbridge(open: bool, dir: DbDir, under: DbUnder)
        Ladder(up: bool)
        Fountain(looted: bool, warned: bool, blessed: bool)
        Throne(looted: bool)
        Sink(pudding: bool, dishwasher: bool, ring: bool)
        Tree(looted: bool, swarm: bool)
        Grave(disturbed: bool, empty: bool)
        Ice(was_moat: bool)
}

pub(crate) fn serialize<S: Serializer>(columns: &[Vec<Tile>], s: S) -> Result<S::Ok, S::Error> {
    let mut runs: Vec<(usize, &Tile)> = Vec::new();
    for tile in columns.iter().flatten() {
        match runs.last_mut() {
            Some((count, same)) if *same == tile => *count += 1,
            _ => runs.push((1, tile)),
        }
    }
    s.collect_seq(runs.into_iter().map(|(count, t)| (count, square(t))))
}

/// `COLNO` columns of `ROWNO` squares. Runs that do not fill them exactly are refused; a
/// count is checked against the room left before a square is written, so no count is trusted
/// with memory.
pub(crate) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Vec<Tile>>, D::Error> {
    d.deserialize_seq(Runs)
}

struct Runs;

impl<'de> Visitor<'de> for Runs {
    type Value = Vec<Vec<Tile>>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "runs of squares that fill the map")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut squares: Vec<Tile> = Vec::with_capacity(AREA);
        while let Some((count, run)) = seq.next_element::<(usize, Square)>()? {
            if count == 0 || count > AREA - squares.len() {
                return Err(A::Error::custom(
                    "a run of squares that does not fit the map",
                ));
            }
            squares.resize(squares.len() + count, tile(run));
        }
        if squares.len() != AREA {
            return Err(A::Error::custom("the runs of squares do not fill the map"));
        }
        Ok(squares.chunks(ROWNO).map(<[Tile]>::to_vec).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Serialize, Deserialize)]
    struct Map(#[serde(with = "super")] Vec<Vec<Tile>>);

    fn plain_squares() -> Vec<Tile> {
        vec![
            Tile::Stone,
            Tile::Corr,
            Tile::Room,
            Tile::DrawbridgeWall,
            Tile::Moat,
            Tile::Pool,
            Tile::Lava,
            Tile::SecretCorr,
            Tile::Water,
            Tile::LavaWall,
            Tile::IronBars,
            Tile::Air,
            Tile::Cloud,
        ]
    }

    /// One square of each variant with values, apart from the default ones.
    fn squares_with_values() -> Vec<Tile> {
        let (up, yes) = (true, true);
        vec![
            Tile::Wall {
                typ: WallType::TuWall,
            },
            Tile::Door {
                state: DoorState::Locked,
                trapped: yes,
            },
            Tile::SecretDoor {
                locked: yes,
                trapped: false,
            },
            Tile::Stairs { up },
            Tile::BranchStairs {
                branch: BranchId::Sokoban,
                level: 7,
                up,
            },
            Tile::Altar {
                align: Alignment::Chaotic,
                shrine: yes,
                sanctum: false,
            },
            Tile::Drawbridge {
                open: false,
                dir: DbDir::West,
                under: DbUnder::Lava,
            },
            Tile::Ladder { up },
            Tile::Fountain {
                looted: yes,
                warned: false,
                blessed: yes,
            },
            Tile::Throne { looted: yes },
            Tile::Sink {
                pudding: yes,
                dishwasher: false,
                ring: yes,
            },
            Tile::Tree {
                looted: false,
                swarm: yes,
            },
            Tile::Grave {
                disturbed: yes,
                empty: false,
            },
            Tile::Ice { was_moat: yes },
        ]
    }

    #[test]
    fn every_variant_comes_back_as_it_was() {
        let mut flat = plain_squares();
        flat.extend(squares_with_values());
        flat.resize(AREA, Tile::Room);
        let map = Map(flat.chunks(ROWNO).map(<[Tile]>::to_vec).collect());
        let json = serde_json::to_string(&map).unwrap();
        assert_eq!(serde_json::from_str::<Map>(&json).unwrap().0, map.0);
    }

    #[test]
    fn equal_squares_are_one_run_over_the_columns() {
        let map = Map(vec![vec![Tile::Stone; ROWNO]; COLNO]);
        let json = serde_json::to_string(&map).unwrap();
        assert_eq!(json, format!(r#"[[{AREA},"Stone"]]"#));
    }

    #[test]
    fn runs_that_do_not_fill_the_map_are_refused() {
        let huge = u64::MAX;
        let bad = [
            "[]".to_string(),
            format!(r#"[[{},"Stone"]]"#, AREA - 1),
            format!(r#"[[{},"Stone"]]"#, AREA + 1),
            format!(r#"[[{AREA},"Stone"],[1,"Room"]]"#),
            format!(r#"[[0,"Room"],[{AREA},"Stone"]]"#),
            format!(r#"[[{huge},"Stone"]]"#),
            // the sum of the two would come round to 0
            format!(r#"[[1,"Stone"],[{huge},"Stone"]]"#),
            r#"[[1e30,"Stone"]]"#.to_string(),
            r#"[[-1,"Stone"]]"#.to_string(),
            r#"[["Stone"]]"#.to_string(),
        ];
        for json in bad {
            assert!(serde_json::from_str::<Map>(&json).is_err(), "{json}");
        }
    }
}
