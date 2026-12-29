//! What a level keeps beside its terrain, as runs ([`crate::runs`]): `sq` and `lit`.

use nethacked_types::ROWNO;
use serde::de::Error;
use serde::{Deserializer, Serializer};

use crate::level_rooms::SqRoom;
use crate::runs;

/// A square of `sq` without field names: `roomno`, the flags as bits, `seenv`, `wall_mode`.
type Form = (u8, u8, u8, u8);

/// The flags of a [`Form`] in the order of their bits.
const FLAGS: u32 = 6;

fn form(room: &SqRoom) -> Form {
    // every field is named: a new one does not compile until the file holds it
    let SqRoom {
        roomno,
        edge,
        horizontal,
        nondiggable,
        nonpasswall,
        candig,
        seenv,
        wall_mode,
        waslit,
    } = *room;
    let flags: [bool; FLAGS as usize] =
        [edge, horizontal, nondiggable, nonpasswall, candig, waslit];
    let bits = flags.iter().rev().fold(0, |b, &f| b << 1 | u8::from(f));
    (roomno, bits, seenv, wall_mode)
}

fn room((roomno, bits, seenv, wall_mode): Form) -> Option<SqRoom> {
    let flag = |n: u32| bits >> n & 1 != 0;
    (bits >> FLAGS == 0).then(|| SqRoom {
        roomno,
        edge: flag(0),
        horizontal: flag(1),
        nondiggable: flag(2),
        nonpasswall: flag(3),
        candig: flag(4),
        seenv,
        wall_mode,
        waslit: flag(5),
    })
}

/// The squares of `sq`: `null` for no entry.
pub(crate) mod sq {
    use super::*;
    use crate::grid::Grid;

    pub(crate) fn serialize<S: Serializer>(
        map: &Grid<Option<SqRoom>>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        runs::write(runs::entries(map), |v| v.map(form), |_| false, s)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<Grid<Option<SqRoom>>, D::Error> {
        let squares = runs::read::<Option<Form>, D>(d, |_| false)?.into_iter();
        let rooms: Option<Vec<Option<SqRoom>>> = squares
            .map(|f| match f {
                Some(f) => room(f).map(Some),
                None => Some(None),
            })
            .collect();
        let rooms = rooms.ok_or_else(|| D::Error::custom("flags that no square has"))?;
        Ok(runs::grid(rooms))
    }
}

/// `lit[x][y]` of a level that has it.
pub(crate) mod lit {
    use super::*;

    pub(crate) fn serialize<S: Serializer>(
        columns: &Option<Vec<Vec<bool>>>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        match columns {
            Some(columns) => runs::write(columns.iter().flatten(), |v| v, |_| false, s),
            None => s.serialize_none(),
        }
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<Option<Vec<Vec<bool>>>, D::Error> {
        let squares = runs::read::<bool, D>(d, |_| false)?;
        Ok(Some(squares.chunks(ROWNO).map(<[bool]>::to_vec).collect()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::Grid;
    use crate::runs::AREA;
    use nethacked_types::{Coord, COLNO};
    use serde::{Deserialize, Serialize};

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Map {
        #[serde(with = "sq")]
        sq: Grid<Option<SqRoom>>,
        #[serde(with = "lit")]
        lit: Option<Vec<Vec<bool>>>,
    }

    #[test]
    fn each_flag_and_value_comes_back_and_no_entry_stays_apart_from_a_default_one() {
        let zero = SqRoom::default();
        let each = [
            zero,
            SqRoom { roomno: 7, ..zero },
            SqRoom { edge: true, ..zero },
            SqRoom {
                horizontal: true,
                ..zero
            },
            SqRoom {
                nondiggable: true,
                ..zero
            },
            SqRoom {
                nonpasswall: true,
                ..zero
            },
            SqRoom {
                candig: true,
                ..zero
            },
            SqRoom { seenv: 255, ..zero },
            SqRoom {
                wall_mode: 7,
                ..zero
            },
            SqRoom {
                waslit: true,
                ..zero
            },
        ];
        let places = each.iter().enumerate();
        let sq = places.map(|(i, &r)| (Coord::new_unchecked(i + 1, i), r));
        let mut columns = vec![vec![false; ROWNO]; COLNO];
        columns[3][4] = true;
        let map = Map {
            sq: sq.collect(),
            lit: Some(columns),
        };
        let json = serde_json::to_string(&map).unwrap();
        assert_eq!(serde_json::from_str::<Map>(&json).unwrap(), map);
    }

    #[test]
    fn a_flag_that_no_square_has_is_refused() {
        let json = |bits| format!(r#"{{"sq":[[{AREA},[0,{bits},0,0]]],"lit":[[{AREA},false]]}}"#);
        assert!(serde_json::from_str::<Map>(&json(63)).is_ok());
        assert!(serde_json::from_str::<Map>(&json(64)).is_err());
    }
}
