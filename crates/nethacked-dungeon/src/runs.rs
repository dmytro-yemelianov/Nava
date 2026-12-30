//! A map as a save and a bones file write it: runs of equal squares, column by column, each
//! `[count, square]`.

use std::fmt;

use nethacked_types::{Coord, COLNO, ROWNO};
use serde::de::{Error, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::grid::Grid;

pub(crate) const AREA: usize = COLNO * ROWNO;

/// Writes `squares`, given column by column, as runs; `form` is a square as the file has it.
/// A square that is `alone` is a run of its own, whatever its neighbours are.
pub(crate) fn write<T: PartialEq + Copy, W: Serialize, S: Serializer>(
    squares: impl Iterator<Item = T>,
    form: impl Fn(T) -> W,
    alone: impl Fn(&T) -> bool,
    s: S,
) -> Result<S::Ok, S::Error> {
    let mut runs: Vec<(usize, T)> = Vec::new();
    for square in squares {
        match runs.last_mut() {
            Some((count, same)) if *same == square && !alone(same) => *count += 1,
            _ => runs.push((1, square)),
        }
    }
    s.collect_seq(runs.into_iter().map(|(count, sq)| (count, form(sq))))
}

/// The `AREA` squares of a map. Runs that do not fill it exactly are refused; a count is
/// checked against the room left before a square is written, and a square that is `alone`, for
/// it owns memory, is not repeated: what is read grows with the file, not with its counts.
pub(crate) fn read<'de, W, D>(d: D, alone: fn(&W) -> bool) -> Result<Vec<W>, D::Error>
where
    W: Deserialize<'de> + Clone,
    D: Deserializer<'de>,
{
    d.deserialize_seq(Runs(alone))
}

struct Runs<W>(fn(&W) -> bool);

impl<'de, W: Deserialize<'de> + Clone> Visitor<'de> for Runs<W> {
    type Value = Vec<W>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "runs of squares that fill the map")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut squares: Vec<W> = Vec::with_capacity(AREA);
        while let Some((count, square)) = seq.next_element::<(usize, W)>()? {
            if count == 0 || count > AREA - squares.len() {
                return Err(A::Error::custom(
                    "a run of squares that does not fit the map",
                ));
            }
            if count > 1 && (self.0)(&square) {
                return Err(A::Error::custom("a run of squares that stand alone"));
            }
            squares.resize(squares.len() + count, square);
        }
        if squares.len() != AREA {
            return Err(A::Error::custom("the runs of squares do not fill the map"));
        }
        Ok(squares)
    }
}

/// The squares of a sparse map, column by column: no entry is `None`, apart from any value.
pub(crate) fn entries<T>(grid: &Grid<Option<T>>) -> impl Iterator<Item = Option<&T>> {
    (0..AREA).map(|i| grid.get(&Coord::new_unchecked(i / ROWNO, i % ROWNO)))
}

/// The sparse map of [`entries`].
pub(crate) fn grid<T>(squares: impl IntoIterator<Item = Option<T>>) -> Grid<Option<T>> {
    let squares = squares.into_iter().enumerate();
    squares
        .filter_map(|(i, v)| Some((Coord::new_unchecked(i / ROWNO, i % ROWNO), v?)))
        .collect()
}

/// `last_seen`: its squares are written by their own serde form. One with an object owns text.
pub(crate) mod last_seen {
    use super::*;
    use crate::LastSeen;

    pub(crate) fn serialize<S: Serializer>(
        map: &Grid<Option<LastSeen>>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        write(entries(map), |v| v, |v| v.is_some_and(owns_text), s)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<Grid<Option<LastSeen>>, D::Error> {
        let alone = |v: &Option<LastSeen>| v.as_ref().is_some_and(owns_text);
        Ok(grid(read(d, alone)?))
    }

    fn owns_text(seen: &LastSeen) -> bool {
        seen.object.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::LastSeen;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Map(#[serde(with = "last_seen")] Grid<Option<LastSeen>>);

    const DAGGER: &str =
        r#"{"object":{"definition":null,"name":"dagger","class":"Weapon","shape":"Object"}}"#;

    fn map(runs: &[(usize, &str)]) -> Result<Map, serde_json::Error> {
        let runs: Vec<_> = runs.iter().map(|(n, sq)| format!("[{n},{sq}]")).collect();
        serde_json::from_str(&format!("[{}]", runs.join(",")))
    }

    /// A name in the file is held once, not once for each square a count claims.
    #[test]
    fn a_square_with_an_object_is_not_repeated() {
        assert!(map(&[(2, DAGGER), (AREA - 2, "null")]).is_err());
        let two = map(&[(1, DAGGER), (1, DAGGER), (AREA - 2, "null")]).unwrap();
        assert_eq!(two.0.len(), 2);
        let written = serde_json::to_string(&two).unwrap();
        assert_eq!(serde_json::from_str::<Map>(&written).unwrap(), two);
    }

    #[test]
    fn a_square_without_an_object_is_repeated() {
        let all = map(&[(AREA, "{}")]).unwrap();
        assert_eq!(all.0.len(), AREA);
        assert_eq!(
            serde_json::to_string(&all).unwrap(),
            format!("[[{AREA},{{}}]]")
        );
    }
}
