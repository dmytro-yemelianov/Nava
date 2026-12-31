//! A file of a pack as text: a value changed in it, with the comments and the form of the rest
//! kept as she wrote them.

use super::fields::Table;
use toml::Value;
use toml_edit::{Array, ArrayOfTables, Decor, DocumentMut, Item, TableLike};

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn said_in(decor: &Decor) -> bool {
    let parts = [decor.prefix(), decor.suffix()].into_iter().flatten();
    parts.filter_map(|p| p.as_str()).any(|p| p.contains('#'))
}

fn value_has(value: &toml_edit::Value) -> bool {
    let inner = match value {
        toml_edit::Value::Array(a) => {
            a.iter().any(value_has) || a.trailing().as_str().is_some_and(|t| t.contains('#'))
        }
        toml_edit::Value::InlineTable(t) => table_has(t),
        _ => false,
    };
    inner || said_in(value.decor())
}

/// Whether there is a comment at a key of `table` or in its value.
fn table_has(table: &dyn TableLike) -> bool {
    table.iter().any(|(key, _)| commented(table, key))
}

/// Whether `key` of `table` has a comment of hers.
pub(super) fn commented(table: &dyn TableLike, key: &str) -> bool {
    let at_key = table.key(key).is_some_and(|k| said_in(k.leaf_decor()));
    let in_value = match table.get(key) {
        Some(Item::Value(v)) => value_has(v),
        Some(Item::Table(t)) => said_in(t.decor()) || table_has(t),
        _ => false,
    };
    at_key || in_value
}

/// `key = value` in `table`; a table keeps its form and the comments in it.
pub(super) fn put(table: &mut dyn TableLike, key: &str, value: &Value) -> Result<(), String> {
    if let (Some(old), Value::Table(new)) =
        (table.get_mut(key).and_then(Item::as_table_like_mut), value)
    {
        let keys: Vec<String> = old.iter().map(|(k, _)| k.to_string()).collect();
        for gone in keys.iter().filter(|k| !new.contains_key(*k)) {
            old.remove(gone);
        }
        return new.iter().try_for_each(|(k, v)| put(old, k, v));
    }
    let mut new: toml_edit::Value = value.to_string().parse().map_err(text)?;
    match table.get_mut(key) {
        Some(Item::Value(old)) => {
            *new.decor_mut() = old.decor().clone();
            *old = new;
        }
        _ => {
            table.remove(key);
            table.insert(key, Item::Value(new));
        }
    }
    Ok(())
}

/// Takes `key` out; where she wrote a comment the value of the original stands instead.
pub(super) fn take_out(
    table: &mut dyn TableLike,
    key: &str,
    original: Option<&Value>,
) -> Result<(), String> {
    match original {
        Some(value) if commented(table, key) => put(table, key, value),
        _ => {
            table.remove(key);
            Ok(())
        }
    }
}

/// The entries of a file: `[[monster]]`, or `monster = [{ … }]`.
pub(super) enum List<'a> {
    Tables(&'a mut ArrayOfTables),
    Values(&'a mut Array),
}

impl List<'_> {
    pub fn of(doc: &mut DocumentMut, table: Table) -> Result<List<'_>, String> {
        let item = doc.entry(table.key());
        let item = item.or_insert(Item::ArrayOfTables(ArrayOfTables::new()));
        match item {
            Item::ArrayOfTables(list) => Ok(List::Tables(list)),
            Item::Value(toml_edit::Value::Array(list)) => Ok(List::Values(list)),
            _ => Err(format!("`{}`?", table.key())),
        }
    }

    fn len(&self) -> usize {
        match self {
            List::Tables(list) => list.len(),
            List::Values(list) => list.len(),
        }
    }

    pub fn entry(&mut self, at: usize) -> Option<&mut dyn TableLike> {
        match self {
            List::Tables(list) => Some(list.get_mut(at)?),
            List::Values(list) => Some(list.get_mut(at)?.as_inline_table_mut()?),
        }
    }

    pub fn index(&mut self, name: &str) -> Option<usize> {
        (0..self.len()).find(|&at| {
            let entry = self.entry(at);
            entry.is_some_and(|e| e.get("name").and_then(Item::as_str) == Some(name))
        })
    }

    pub fn push(&mut self, entry: toml_edit::Table) {
        match self {
            List::Tables(list) => list.push(entry),
            List::Values(list) => list.push(entry.into_inline_table()),
        }
    }

    pub fn remove(&mut self, at: usize) {
        match self {
            List::Tables(list) => list.remove(at),
            List::Values(list) => {
                list.remove(at);
            }
        }
    }

    /// Whether the entry says nothing but its name, not even a comment.
    pub fn says_nothing(&mut self, at: usize) -> bool {
        let around = match self {
            List::Tables(list) => list.get(at).is_some_and(|t| said_in(t.decor())),
            List::Values(list) => list.get(at).is_some_and(|v| said_in(v.decor())),
        };
        let entry = self.entry(at);
        !around && entry.is_some_and(|e| e.len() == 1 && !table_has(e))
    }
}

/// Takes the list out of the file when it is empty and she wrote nothing in it.
pub(super) fn drop_empty(doc: &mut DocumentMut, table: Table) -> Result<(), String> {
    if List::of(doc, table)?.len() == 0 && !commented(doc.as_table(), table.key()) {
        doc.remove(table.key());
    }
    Ok(())
}
