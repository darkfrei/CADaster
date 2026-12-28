// the names of the keys in scripts
/// the keys a script calls by a word: `key enter`. Every other key is its letter, or u+ and its number
const KEY_NAMES: [(&str, char); 10] = [
    ("enter", '\n'), ("tab", '\t'), ("esc", '\x1b'), ("back", '\x08'), ("delete", '\x7f'), ("f1", crate::panel_head::HELP_KEY),
    ("up", crate::command_line::UP), ("down", crate::command_line::DOWN), ("left", crate::command_line::LEFT), ("right", crate::command_line::RIGHT),
];

/// the key a script means with this word
pub(crate) fn key_named(k: &str) -> Result<char, String> {
    if let Some(n) = KEY_NAMES.iter().find(|n| n.0 == k) {
        return Ok(n.1);
    }
    // u+e004: a key by its number (the buttons that have no letter)
    if let Some(n) = k.strip_prefix("u+") {
        return u32::from_str_radix(n, 16).ok().and_then(char::from_u32).ok_or(String::from("key: u+ needs a hex number"));
    }
    let mut letters = k.chars();
    match (letters.next(), letters.next()) {
        (Some(c), None) => Ok(c),
        _ => Err(format!("key: there is no key called {k}. The names: {}; else one letter or digit, or u+ with the number of a key (u+e004)", KEY_NAMES.map(|n| n.0).join(", "))),
    }
}
