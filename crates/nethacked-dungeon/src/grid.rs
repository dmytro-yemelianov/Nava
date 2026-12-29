//! One value per map square, held in an array.
//!
//! A `Grid<T>` made with `filled` or `of` has a value on every square. A
//! `Grid<Option<T>>` is also a map from squares to values: a square with no
//! entry is `None`, which is apart from an entry that holds a default value.
//! An empty one holds no array.

use nethacked_types::{Coord, COLNO, ROWNO};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Squares in `Coord` order: column by column.
#[derive(Clone)]
pub struct Grid<T>(Vec<T>);

/// Where `c` is in a grid's array; nowhere when it is off the map.
fn place(c: Coord) -> Option<usize> {
    (c.x < COLNO && c.y < ROWNO).then(|| c.x * ROWNO + c.y)
}

fn square(i: usize) -> Coord {
    Coord::new_unchecked(i / ROWNO, i % ROWNO)
}

fn on_map(c: Coord) -> usize {
    place(c).expect("a square of the map")
}

impl<T: Clone> Grid<T> {
    pub fn filled(value: T) -> Self {
        Self(vec![value; COLNO * ROWNO])
    }

    pub fn of(items: impl IntoIterator<Item = (Coord, T)>, empty: T) -> Self {
        let mut grid = Self::filled(empty);
        for (c, value) in items {
            grid.0[on_map(c)] = value;
        }
        grid
    }

    /// The value on `c`, of a grid that has one on every square.
    pub fn at(&self, c: Coord) -> &T {
        &self.0[on_map(c)]
    }
}

/// The place of one square of a map, filled or not.
pub struct Entry<'a, T>(&'a mut Option<T>);

impl<'a, T> Entry<'a, T> {
    pub fn or_insert(self, value: T) -> &'a mut T {
        self.0.get_or_insert(value)
    }

    pub fn or_insert_with(self, value: impl FnOnce() -> T) -> &'a mut T {
        self.0.get_or_insert_with(value)
    }

    pub fn or_default(self) -> &'a mut T
    where
        T: Default,
    {
        self.0.get_or_insert_with(T::default)
    }
}

impl<T> Grid<Option<T>> {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn get(&self, c: &Coord) -> Option<&T> {
        self.0.get(place(*c)?)?.as_ref()
    }

    pub fn get_mut(&mut self, c: &Coord) -> Option<&mut T> {
        self.0.get_mut(place(*c)?)?.as_mut()
    }

    pub fn contains_key(&self, c: &Coord) -> bool {
        self.get(c).is_some()
    }

    /// The cell of `c`. A square off the map has none: to write one is a bug.
    fn cell(&mut self, c: Coord) -> &mut Option<T> {
        let i = on_map(c);
        if self.0.is_empty() {
            self.0.resize_with(COLNO * ROWNO, || None);
        }
        &mut self.0[i]
    }

    pub fn insert(&mut self, c: Coord, value: T) -> Option<T> {
        self.cell(c).replace(value)
    }

    pub fn remove(&mut self, c: &Coord) -> Option<T> {
        self.0.get_mut(place(*c)?)?.take()
    }

    pub fn entry(&mut self, c: Coord) -> Entry<'_, T> {
        Entry(self.cell(c))
    }

    pub fn retain(&mut self, mut keep: impl FnMut(Coord, &mut T) -> bool) {
        for (i, cell) in self.0.iter_mut().enumerate() {
            if cell.as_mut().is_some_and(|v| !keep(square(i), v)) {
                *cell = None;
            }
        }
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// The entries, in `Coord` order.
    pub fn iter(&self) -> impl Iterator<Item = (Coord, &T)> {
        let cells = self.0.iter().enumerate();
        cells.filter_map(|(i, v)| Some((square(i), v.as_ref()?)))
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Coord, &mut T)> {
        let cells = self.0.iter_mut().enumerate();
        cells.filter_map(|(i, v)| Some((square(i), v.as_mut()?)))
    }

    pub fn keys(&self) -> impl Iterator<Item = Coord> + '_ {
        self.iter().map(|(c, _)| c)
    }

    pub fn values(&self) -> impl Iterator<Item = &T> {
        self.0.iter().filter_map(Option::as_ref)
    }

    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.0.iter_mut().filter_map(Option::as_mut)
    }

    pub fn len(&self) -> usize {
        self.values().count()
    }

    pub fn is_empty(&self) -> bool {
        self.values().next().is_none()
    }
}

/// The entry of `c`; to index a square that has none is a bug, as with a `HashMap`.
impl<T> std::ops::Index<&Coord> for Grid<Option<T>> {
    type Output = T;

    fn index(&self, c: &Coord) -> &T {
        self.get(c).expect("an entry for the square")
    }
}

impl<T> Default for Grid<Option<T>> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> FromIterator<(Coord, T)> for Grid<Option<T>> {
    fn from_iter<I: IntoIterator<Item = (Coord, T)>>(iter: I) -> Self {
        let mut grid = Self::new();
        for (c, value) in iter {
            grid.insert(c, value);
        }
        grid
    }
}

/// Two maps are equal when their entries are, whether or not one holds an
/// array it has emptied.
impl<T: PartialEq> PartialEq for Grid<Option<T>> {
    fn eq(&self, other: &Self) -> bool {
        self.iter().eq(other.iter())
    }
}

impl<T: Eq> Eq for Grid<Option<T>> {}

impl<T: std::fmt::Debug> std::fmt::Debug for Grid<Option<T>> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

/// A coordinate-sorted sequence of `(Coord, value)` pairs.
impl<T: Serialize> Serialize for Grid<Option<T>> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(self.iter())
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Grid<Option<T>> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let entries: Vec<(Coord, T)> = Vec::deserialize(d)?;
        Ok(entries.into_iter().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_off_the_map_has_no_value() {
        let mut map: Grid<Option<u8>> = Grid::new();
        map.insert(Coord::new_unchecked(1, 0), 7);
        for off in [(0, ROWNO), (COLNO, 0), (usize::MAX, usize::MAX)] {
            let off = Coord::new_unchecked(off.0, off.1);
            assert_eq!(map.get(&off), None);
            assert_eq!(map.remove(&off), None);
        }
        assert_eq!(map.len(), 1);
    }

    #[test]
    fn no_entry_is_apart_from_a_default_value() {
        let at = Coord::new_unchecked(3, 4);
        let mut map: Grid<Option<u8>> = Grid::new();
        assert_eq!(map.get(&at), None);
        map.entry(at).or_default();
        assert_eq!(map.get(&at), Some(&0));
        assert_ne!(map, Grid::new());
        map.remove(&at);
        assert_eq!(map, Grid::new());
    }

    #[test]
    fn it_is_saved_as_the_pairs_in_coordinate_order() {
        let later = Coord::new_unchecked(2, 0);
        let first = Coord::new_unchecked(1, 5);
        let map: Grid<Option<u8>> = [(later, 1), (first, 2)].into_iter().collect();
        let json = serde_json::to_string(&map).unwrap();
        assert_eq!(
            json,
            serde_json::to_string(&[(first, 2), (later, 1)]).unwrap()
        );
        assert_eq!(
            serde_json::from_str::<Grid<Option<u8>>>(&json).unwrap(),
            map
        );
    }
}
