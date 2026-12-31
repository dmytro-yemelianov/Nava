//! The forms of the names that the codes of a quest text put in: seven cases,
//! singular and plural (`data/quest/names.tsv`, `data/ranks.uk.tsv`).

static NAMES: &str = include_str!("../../data/quest/names.tsv");
static RANKS: &str = include_str!("../../data/ranks.uk.tsv");

/// What a name is the name of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameKind {
    /// A leader, a nemesis or a guardian.
    Person,
    /// A home, an intermediate place or a dungeon.
    Place,
    /// A quest artifact.
    Artifact,
    /// An artifact's name without its "of ..." (`%O`).
    Short,
    /// A god.
    God,
    /// A role.
    Role,
    /// Sister, brother, daughter, son, god and goddess.
    Word,
    /// The adjective of an alignment.
    Align,
}

impl NameKind {
    fn key(self) -> &'static str {
        match self {
            Self::Person => "person",
            Self::Place => "place",
            Self::Artifact => "artifact",
            Self::Short => "short",
            Self::God => "god",
            Self::Role => "role",
            Self::Word => "word",
            Self::Align => "align",
        }
    }
}

/// The grammatical gender of a Ukrainian name, or its plural.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Gender {
    Masculine,
    Feminine,
    Neuter,
    Plural,
}

impl Gender {
    fn from_code(code: &str) -> Self {
        match code {
            "f" => Self::Feminine,
            "n" => Self::Neuter,
            "pl" => Self::Plural,
            _ => Self::Masculine,
        }
    }
}

/// A name in the cases nom, gen, dat, acc, ins, loc, voc.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Forms {
    /// The gender the name agrees as.
    pub gender: Gender,
    /// The singular; the only number of a plural name.
    pub singular: [&'static str; 7],
    /// The plural.
    pub plural: [&'static str; 7],
    /// "у" or "на", before the locative of a place.
    pub preposition: &'static str,
}

fn seven(list: &'static str) -> Option<[&'static str; 7]> {
    let forms: Vec<&str> = list.split(',').collect();
    <[&str; 7]>::try_from(forms)
        .ok()
        .filter(|f| f.iter().all(|w| !w.is_empty()))
}

/// The forms of `en`; an alignment has a row for each gender.
pub fn name_forms(kind: NameKind, en: &str, gender: Option<Gender>) -> Option<Forms> {
    let rows = NAMES.lines().filter(|l| !l.starts_with('#'));
    rows.map(|row| row.split('\t').collect::<Vec<_>>())
        .filter(|f| f.len() >= 5 && f[0] == kind.key() && f[1].eq_ignore_ascii_case(en))
        .find(|f| gender.is_none_or(|g| Gender::from_code(f[2]) == g))
        .and_then(|f| {
            Some(Forms {
                gender: Gender::from_code(f[2]),
                singular: seven(f[3])?,
                plural: seven(f[4])?,
                preposition: f.get(5).copied().unwrap_or_default(),
            })
        })
}

/// The forms of the rank C calls `en`, for a hero of either gender.
pub fn rank_forms(en: &str, female: bool) -> Option<Forms> {
    let rows = RANKS.lines().filter(|l| !l.starts_with('#'));
    let row = rows
        .map(|row| row.split('\t').collect::<Vec<_>>())
        .find(|f| f.len() == 6 && f[0].eq_ignore_ascii_case(en))?;
    let at = if female { 4 } else { 2 };
    Some(Forms {
        gender: match female {
            true => Gender::Feminine,
            false => Gender::Masculine,
        },
        singular: seven(row[at])?,
        plural: seven(row[at + 1])?,
        preposition: "",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(table: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
        let rows = table.lines().filter(|l| !l.starts_with('#'));
        rows.map(|row| row.split('\t').collect())
    }

    #[test]
    fn every_row_of_the_tables_has_seven_forms_of_each_number() {
        for row in rows(NAMES) {
            assert_eq!(row.len(), 6, "{row:?}");
            assert!(["m", "f", "n", "pl"].contains(&row[2]), "{row:?}");
            assert!(seven(row[3]).is_some(), "{row:?}");
            assert!(seven(row[4]).is_some(), "{row:?}");
        }
        for row in rows(RANKS) {
            assert_eq!(row.len(), 6, "{row:?}");
            assert!(row[2..].iter().all(|f| seven(f).is_some()), "{row:?}");
            let title = row[1];
            let own = [row[2], row[4]].map(|f| f.split(',').next());
            assert!(own.contains(&Some(title)), "{row:?}");
        }
    }
}
