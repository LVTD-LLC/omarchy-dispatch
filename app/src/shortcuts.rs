//! Data for the shortcut checker at `/tools/omarchy-shortcuts`: every default Omarchy shortcut,
//! generated from Omarchy's source by `scripts/omarchy_shortcuts.py`. Parsed and rendered once.

use maud::Markup;
use serde::Deserialize;
use std::sync::LazyLock;

pub const PATH: &str = "/tools/omarchy-shortcuts";
pub const TITLE: &str = "Omarchy shortcuts: check a key or print the list";
pub const DESCRIPTION: &str = "See if a key combination is free in Omarchy, get the exact line that changes it, and search or print every default shortcut.";
/// Last content change, for the sitemap and structured data.
pub const UPDATED: &str = "2026-12-29";

#[derive(Deserialize)]
pub struct Shortcuts {
    /// The Omarchy release the list was generated from.
    pub version: String,
    pub rows: Vec<Row>,
}

/// One printed line. Numbered shortcuts such as Super + 1 to 0 share a row.
#[derive(Deserialize)]
pub struct Row {
    pub group: String,
    pub label: String,
    pub does: String,
    /// Belongs to an app that Omarchy's Remove Preinstalls takes away.
    pub app: bool,
    pub binds: Vec<Bind>,
}

#[derive(Deserialize)]
pub struct Bind {
    /// `super+shift+alt+f`: one name per combination, whatever the spelling.
    pub chord: String,
    /// The text Omarchy uses. `o.rebind` misses the old shortcut if it differs.
    pub spelled: String,
    pub does: String,
}

/// A key's name in `Bind::chord`, its label, and the spelling for a new shortcut.
type Key = (&'static str, &'static str, &'static str);

/// Keys offered by the checker, by group. Omarchy writes number keys as key codes, so new ones match.
pub const KEYS: &[(&str, &[Key])] = &[
    (
        "Letters",
        &[
            ("a", "A", "A"),
            ("b", "B", "B"),
            ("c", "C", "C"),
            ("d", "D", "D"),
            ("e", "E", "E"),
            ("f", "F", "F"),
            ("g", "G", "G"),
            ("h", "H", "H"),
            ("i", "I", "I"),
            ("j", "J", "J"),
            ("k", "K", "K"),
            ("l", "L", "L"),
            ("m", "M", "M"),
            ("n", "N", "N"),
            ("o", "O", "O"),
            ("p", "P", "P"),
            ("q", "Q", "Q"),
            ("r", "R", "R"),
            ("s", "S", "S"),
            ("t", "T", "T"),
            ("u", "U", "U"),
            ("v", "V", "V"),
            ("w", "W", "W"),
            ("x", "X", "X"),
            ("y", "Y", "Y"),
            ("z", "Z", "Z"),
        ],
    ),
    (
        "Numbers",
        &[
            ("1", "1", "code:10"),
            ("2", "2", "code:11"),
            ("3", "3", "code:12"),
            ("4", "4", "code:13"),
            ("5", "5", "code:14"),
            ("6", "6", "code:15"),
            ("7", "7", "code:16"),
            ("8", "8", "code:17"),
            ("9", "9", "code:18"),
            ("0", "0", "code:19"),
        ],
    ),
    (
        "Other keys",
        &[
            ("return", "Return (Enter)", "RETURN"),
            ("space", "Space", "SPACE"),
            ("tab", "Tab", "TAB"),
            ("escape", "Escape", "ESCAPE"),
            ("backspace", "Backspace", "BACKSPACE"),
            ("delete", "Delete", "Delete"),
            ("insert", "Insert", "Insert"),
            ("home", "Home", "Home"),
            ("end", "End", "End"),
            ("page_up", "Page Up", "Page_Up"),
            ("page_down", "Page Down", "Page_Down"),
            ("print", "Print Screen", "PRINT"),
            ("left", "Left", "LEFT"),
            ("right", "Right", "RIGHT"),
            ("up", "Up", "UP"),
            ("down", "Down", "DOWN"),
        ],
    ),
    (
        "Punctuation (US keyboard)",
        &[
            ("comma", ", (comma)", "comma"),
            ("period", ". (period)", "period"),
            ("slash", "/ (slash)", "slash"),
            ("semicolon", "; (semicolon)", "semicolon"),
            ("apostrophe", "' (apostrophe)", "apostrophe"),
            ("bracketleft", "[ (left bracket)", "code:34"),
            ("bracketright", "] (right bracket)", "code:35"),
            ("backslash", "\\ (backslash)", "backslash"),
            ("minus", "- (minus)", "code:20"),
            ("equal", "= (equals)", "code:21"),
            ("grave", "` (backtick)", "code:49"),
        ],
    ),
    (
        "Function keys",
        &[
            ("f1", "F1", "F1"),
            ("f2", "F2", "F2"),
            ("f3", "F3", "F3"),
            ("f4", "F4", "F4"),
            ("f5", "F5", "F5"),
            ("f6", "F6", "F6"),
            ("f7", "F7", "F7"),
            ("f8", "F8", "F8"),
            ("f9", "F9", "F9"),
            ("f10", "F10", "F10"),
            ("f11", "F11", "F11"),
            ("f12", "F12", "F12"),
        ],
    ),
];

pub fn data() -> &'static Shortcuts {
    static DATA: LazyLock<Shortcuts> = LazyLock::new(|| {
        serde_json::from_str(include_str!("../content/tools/omarchy-shortcuts.json"))
            .expect("shortcut data must be valid before serving")
    });
    &DATA
}

/// The page is the same for everyone, so it is built once per process.
pub fn body() -> Markup {
    static BODY: LazyLock<Markup> = LazyLock::new(|| crate::views::tools::shortcuts(data()));
    BODY.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn each_combination_is_listed_once_and_new_ones_use_the_same_key_spelling() {
        let keys: HashSet<_> = KEYS.iter().flat_map(|(_, keys)| keys.iter()).collect();
        let mut chords = HashSet::new();
        for bind in data().rows.iter().flat_map(|row| &row.binds) {
            assert!(chords.insert(&bind.chord), "{} is listed twice", bind.chord);
            let name = bind.chord.rsplit('+').next().unwrap();
            let spelled = bind.spelled.rsplit('+').next().unwrap().trim();
            if let Some(key) = keys.iter().find(|key| key.0 == name) {
                assert!(key.2.eq_ignore_ascii_case(spelled), "{} should be spelled {spelled}", key.1);
            }
        }
        assert!(chords.len() > 200);
        // The two spellings that people get wrong by hand.
        let spelled = |chord: &str| {
            data().rows.iter().flat_map(|row| &row.binds).find(|bind| bind.chord == chord).unwrap().spelled.as_str()
        };
        assert_eq!(spelled("super+1"), "SUPER + code:10");
        assert_eq!(spelled("super+shift+alt+f"), "SUPER + ALT + SHIFT + F");
    }
}
