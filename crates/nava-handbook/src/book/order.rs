//! The order of names, near what a browser's `Intl.Collator` gives: marks before digits,
//! digits by their number, letters without regard to case, the Ukrainian ones in the order
//! of their alphabet and before the Latin.

const MARKS: &str = " _-–—,;:!?.'’\"«»()[]{}@*/\\&#%";
const UKRAINIAN: &str = "абвгґдеєжзиіїйклмнопрстуфхцчшщьюя";

/// The letters, then their case: of two names with the same letters the small one is first.
pub type Key = (Vec<(u8, u64)>, Vec<bool>);

fn place(all: &str, c: char) -> Option<u64> {
    all.chars().position(|a| a == c).map(|at| at as u64)
}

/// What to sort names by.
pub fn key(name: &str) -> Key {
    let mut out: Vec<(u8, u64)> = Vec::new();
    let mut in_number = false;
    for c in name.to_lowercase().chars() {
        let digit = c.to_digit(10).map(u64::from);
        if let (Some(d), true, Some(last)) = (digit, in_number, out.last_mut()) {
            last.1 = last.1.saturating_mul(10).saturating_add(d);
            continue;
        }
        in_number = digit.is_some();
        out.push(match (digit, place(MARKS, c), place(UKRAINIAN, c)) {
            (Some(d), ..) => (1, d),
            (_, Some(mark), _) => (0, mark),
            (.., Some(letter)) => (2, letter),
            _ => (3, u64::from(u32::from(c))),
        });
    }
    (out, name.chars().map(char::is_uppercase).collect())
}

#[cfg(test)]
mod tests {
    use super::key;

    #[test]
    fn names_stand_as_a_reader_looks_for_them() {
        let sorted = ["Depth 2", "depth 10", "zorn", "Zorn"];
        assert!(sorted.windows(2).all(|w| key(w[0]) < key(w[1])));
        let sorted = ["ґава", "дух", "єнот", "іній", "їжак", "K-пайок"];
        assert!(sorted.windows(2).all(|w| key(w[0]) < key(w[1])));
    }
}
