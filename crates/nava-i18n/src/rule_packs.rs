//! What the terminal's editor of rule packs says of its own. The words it shares with the web
//! page come from there (`nava-tui/data/pack-words.json`).

use crate::{Locale, Messages};

/// A line of the editor with nothing to fill in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackLine {
    Title,
    PlayOriginal,
    Own,
    Ready,
    Installed,
    New,
    NewName,
    NewEntry,
    Play,
    CopyReady,
    IsReady,
    Name,
    Version,
    About,
    Mechanics,
    Entries,
    Check,
    Differences,
    ChangedFirst,
    NewMark,
    RemovedMark,
    Changed,
    UkrainianName,
    TakeBack,
    TakeOut,
    NotSet,
    NothingFound,
    NameTaken,
    NameEnglish,
    NameNeeded,
    NoFolder,
    NothingToUndo,
    Undone,
    /// The game saved under her name has other rules than those she chose.
    SavedOther,
    ListKeys,
    PackKeys,
    RowKeys,
    TableKeys,
    TypeKeys,
    ReadKeys,
}

impl PackLine {
    fn english(self) -> &'static str {
        match self {
            PackLine::Title => "Rule packs",
            PackLine::PlayOriginal => "Play by the original rules",
            PackLine::Own => "Yours",
            PackLine::Ready => "Come with the game",
            PackLine::Installed => "Built packs",
            PackLine::New => "A new pack…",
            PackLine::NewName => "Name of the new pack:",
            PackLine::NewEntry => "English name of the new entry:",
            PackLine::Play => "Play with this pack",
            PackLine::CopyReady => "Make your own pack from this one…",
            PackLine::IsReady => {
                "This pack comes with the game and is not changed: make your own from it."
            }
            PackLine::Name => "name",
            PackLine::Version => "version",
            PackLine::About => "description",
            PackLine::Mechanics => "Mechanics",
            PackLine::Entries => "Monsters, items and roles",
            PackLine::Check => "Check",
            PackLine::Differences => "Differences from the original",
            PackLine::ChangedFirst => "Type to search. What the pack changes comes first.",
            PackLine::NewMark => "new",
            PackLine::RemovedMark => "removed",
            PackLine::Changed => "changed",
            PackLine::UkrainianName => "Ukrainian name",
            PackLine::TakeBack => "Give everything here back to the original",
            PackLine::TakeOut => "Take this entry out of the pack",
            PackLine::NotSet => "not set",
            PackLine::NothingFound => "Nothing found.",
            PackLine::NameTaken => "There is an entry with this name already.",
            PackLine::NameEnglish => {
                "The name must be in Latin letters; the Ukrainian one comes next."
            }
            PackLine::NameNeeded => "A name is needed.",
            PackLine::NoFolder => "The system names no folder where packs could be kept.",
            PackLine::NothingToUndo => "There is nothing to undo.",
            PackLine::Undone => "The last change is undone.",
            PackLine::SavedOther => {
                "A game is saved under other rules: start without --packs or with another -u."
            }
            PackLine::ListKeys => "Enter: open   Del: delete yours   Esc: close",
            PackLine::PackKeys => "Enter: open or change   Ctrl+Z: undo   Esc: back",
            PackLine::RowKeys => {
                "Enter: change   Left/Right: choose   Del: original   Ctrl+Z: undo   Esc: back"
            }
            PackLine::TableKeys => {
                "Enter: open   Ctrl+N: new one like this   Ctrl+Z: undo   Esc: back"
            }
            PackLine::TypeKeys => "Enter: keep   Esc: leave as it was",
            PackLine::ReadKeys => "Up/Down, PgUp/PgDn: scroll   Esc: back",
        }
    }

    fn ukrainian(self) -> &'static str {
        match self {
            PackLine::Title => "Набори правил",
            PackLine::PlayOriginal => "Грати за правилами оригіналу",
            PackLine::Own => "Ваші",
            PackLine::Ready => "Готові",
            PackLine::Installed => "Зібрані набори",
            PackLine::New => "Новий набір…",
            PackLine::NewName => "Назва нового набору:",
            PackLine::NewEntry => "Англійська назва нового запису:",
            PackLine::Play => "Грати з цим набором",
            PackLine::CopyReady => "Зробити з нього свій набір…",
            PackLine::IsReady => "Готовий набір не змінюється: зробіть із нього свій.",
            PackLine::Name => "назва",
            PackLine::Version => "версія",
            PackLine::About => "опис",
            PackLine::Mechanics => "Механіка",
            PackLine::Entries => "Чудовиська, речі й ролі",
            PackLine::Check => "Перевірка",
            PackLine::Differences => "Відмінності від оригіналу",
            PackLine::ChangedFirst => "Друкуйте, щоб шукати. Спершу йде те, що змінює набір.",
            PackLine::NewMark => "нове",
            PackLine::RemovedMark => "прибрано",
            PackLine::Changed => "змінено",
            PackLine::UkrainianName => "українська назва",
            PackLine::TakeBack => "Повернути тут усе, як в оригіналі",
            PackLine::TakeOut => "Прибрати цей запис із набору",
            PackLine::NotSet => "не задано",
            PackLine::NothingFound => "Нічого не знайдено.",
            PackLine::NameTaken => "Запис із такою назвою вже є.",
            PackLine::NameEnglish => "Назва має бути латинкою; українську впишете далі.",
            PackLine::NameNeeded => "Потрібна назва.",
            PackLine::NoFolder => "Система не дає теки, де можна тримати набори.",
            PackLine::NothingToUndo => "Скасовувати нічого.",
            PackLine::Undone => "Останню зміну скасовано.",
            PackLine::SavedOther => {
                "Є збережена гра за іншими правилами: запустіть без --packs або з іншим -u."
            }
            PackLine::ListKeys => "Enter: відкрити   Del: видалити свій   Esc: закрити",
            PackLine::PackKeys => "Enter: відкрити чи змінити   Ctrl+Z: скасувати   Esc: назад",
            PackLine::RowKeys => {
                "Enter: змінити   ←/→: вибрати   Del: оригінал   Ctrl+Z: скасувати   Esc: назад"
            }
            PackLine::TableKeys => {
                "Enter: відкрити   Ctrl+N: нове за зразком   Ctrl+Z: скасувати   Esc: назад"
            }
            PackLine::TypeKeys => "Enter: зберегти   Esc: лишити, як було",
            PackLine::ReadKeys => "↑/↓, PgUp/PgDn: гортати   Esc: назад",
        }
    }

    pub fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => self.english(),
            Locale::Uk => self.ukrainian(),
        }
    }
}

impl Messages {
    /// Beside a changed value: what the original has.
    pub fn pack_original(value: &str, locale: Locale) -> String {
        match locale {
            Locale::En => format!("original: {value}"),
            Locale::Uk => format!("в оригіналі: {value}"),
        }
    }

    /// How many values a part of the pack changes.
    pub fn pack_changed(count: usize, locale: Locale) -> String {
        match locale {
            Locale::En => format!("changed: {count}"),
            Locale::Uk => format!("змінено: {count}"),
        }
    }

    pub fn pack_found(errors: usize, warnings: usize, locale: Locale) -> String {
        match locale {
            Locale::En => format!("errors: {errors}, warnings: {warnings}"),
            Locale::Uk => format!("помилок: {errors}, попереджень: {warnings}"),
        }
    }

    /// The question before the files of a pack are deleted; `y` answers it.
    pub fn pack_delete(name: &str, locale: Locale) -> String {
        match locale {
            Locale::En => {
                format!("Delete the files of \"{name}\"? A game saved with it stays. [yn]")
            }
            Locale::Uk => {
                format!("Видалити файли набору «{name}»? Збережена з ним гра лишиться. [yn]")
            }
        }
    }

    /// The start's line that opens the rule packs, with the rules of the game to come.
    pub fn chooser_packs(rules: Option<&str>, locale: Locale) -> String {
        match (locale, rules) {
            (Locale::En, None) => "F3 - Rule packs: the original".into(),
            (Locale::En, Some(name)) => format!("F3 - Rule packs: {name}"),
            (Locale::Uk, None) => "F3 - Набори правил: оригінал".into(),
            (Locale::Uk, Some(name)) => format!("F3 - Набори правил: {name}"),
        }
    }
}
