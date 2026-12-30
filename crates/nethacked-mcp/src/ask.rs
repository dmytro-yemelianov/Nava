//! A prompt of the command path as the client is asked it.

use nethacked_agent::{MenuItem, MenuMode, Prompt, PromptKind};

use crate::turn::{Ask, AskKind, Choice};

/// Whether a menu row is a choice: a heading and a line of text have no key.
pub(crate) fn picks(item: &MenuItem) -> bool {
    !item.heading && !item.keys.is_empty()
}

/// The key that answers for row `n` of `items`: its letter, or its number where the letter
/// does not tell it from another row.
pub(crate) fn row_key(items: &[MenuItem], n: usize) -> String {
    let letter = items[n].keys.chars().next();
    let others = |c| {
        let rows = items.iter().filter(|item| picks(item));
        rows.filter(|item| item.keys.starts_with(c)).count()
    };
    match letter {
        Some(c) if others(c) == 1 => c.to_string(),
        _ => n.to_string(),
    }
}

fn choice(key: impl ToString, text: &str) -> Choice {
    Choice {
        key: Some(key.to_string()),
        text: text.to_string(),
        ticked: false,
    }
}

fn menu_choices(items: &[MenuItem]) -> Vec<Choice> {
    let rows = items.iter().enumerate();
    // a blank row of the window is no choice and says nothing
    let rows = rows.filter(|(_, item)| picks(item) || !item.text.is_empty());
    rows.map(|(n, item)| Choice {
        key: picks(item).then(|| row_key(items, n)),
        text: item.text.clone(),
        ticked: item.ticked,
    })
    .collect()
}

pub(crate) fn ask_of(prompt: &Prompt) -> Ask {
    let (kind, choices) = match &prompt.kind {
        PromptKind::Item {
            candidates, all, ..
        } => {
            let listed = if candidates.is_empty() {
                all
            } else {
                candidates
            };
            let choices = listed.iter().map(|item| choice(item.letter, &item.name));
            (AskKind::Item, choices.collect())
        }
        PromptKind::Direction => (AskKind::Direction, Vec::new()),
        PromptKind::Position => (AskKind::Position, Vec::new()),
        PromptKind::YesNo { choices, .. } => {
            let keys = choices.chars().map(|key| choice(key, ""));
            (AskKind::YesNo, keys.collect())
        }
        // a window is turned before it could be asked
        PromptKind::Text | PromptKind::Page { .. } => (AskKind::Text, Vec::new()),
        PromptKind::Menu { items, mode } => {
            let kind = match mode {
                MenuMode::Any => AskKind::MenuAny,
                MenuMode::One | MenuMode::None => AskKind::Menu,
            };
            (kind, menu_choices(items))
        }
    };
    Ask {
        text: prompt.text.clone(),
        kind,
        choices,
    }
}
