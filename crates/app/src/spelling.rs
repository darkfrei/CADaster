//! The program writes "center". Up to 0.0.139 it wrote the other spelling, and that one stays accepted wherever a person
//! typed it or a file holds it: command words, setting names, names of buttons in lessons, names of pictures.
use std::borrow::Cow;

/// the words as they are written now; what is already so is not copied
pub(crate) fn american(words: &str) -> Cow<'_, str> {
    const OLD: [(&str, &str); 4] = [("centred", "centered"), ("Centred", "Centered"), ("centre", "center"), ("Centre", "Center")];
    if !OLD.iter().any(|o| words.contains(o.0)) {
        return Cow::Borrowed(words);
    }
    Cow::Owned(OLD.iter().fold(words.to_string(), |s, o| s.replace(o.0, o.1)))
}

#[cfg(test)]
#[path = "spelling_tests.rs"]
mod tests;
