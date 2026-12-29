//! A map as a save and a bones file write it: runs of equal squares, column by column, each
//! `[count, square]`.

use std::fmt;
use std::marker::PhantomData;

use nethacked_types::{Coord, COLNO, ROWNO};
use serde::de::{Error, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::grid::Grid;

pub(crate) const AREA: usize = COLNO * ROWNO;

/// Writes `squares`, given column by column, as runs; `form` is a square as the file has it.
pub(crate) fn write<T: PartialEq + Copy, W: Serialize, S: Serializer>(
    squares: impl Iterator<Item = T>,
    form: impl Fn(T) -> W,
    s: S,
) -> Result<S::Ok, S::Error> {
    let mut runs: Vec<(usize, T)> = Vec::new();
    for square in squares {
        match runs.last_mut() {
            Some((count, same)) if *same == square => *count += 1,
            _ => runs.push((1, square)),
        }
    }
    s.collect_seq(runs.into_iter().map(|(count, sq)| (count, form(sq))))
}

/// The `AREA` squares of a map. Runs that do not fill it exactly are refused; a count is
/// checked against the room left before a square is written, so no count is trusted with
/// memory.
pub(crate) fn read<'de, W, D>(d: D) -> Result<Vec<W>, D::Error>
where
    W: Deserialize<'de> + Clone,
    D: Deserializer<'de>,
{
    d.deserialize_seq(Runs(PhantomData))
}

struct Runs<W>(PhantomData<W>);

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

/// A sparse map whose squares are written by their own serde form.
pub(crate) mod sparse {
    use super::*;

    pub(crate) fn serialize<T: Serialize + PartialEq, S: Serializer>(
        map: &Grid<Option<T>>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        write(entries(map), |v| v, s)
    }

    pub(crate) fn deserialize<'de, T, D>(d: D) -> Result<Grid<Option<T>>, D::Error>
    where
        T: Deserialize<'de> + Clone,
        D: Deserializer<'de>,
    {
        Ok(grid(read::<Option<T>, D>(d)?))
    }
}
