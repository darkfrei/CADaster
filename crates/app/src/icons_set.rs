// the built-in set of pictures beyond the first 24: the text file icons_set.txt (made by
// tools/icons/gen.py) is read once. Lines:
//   G <group name>            a group of the contact sheet
//   T <thing id>              a thing of that group (its variants are <id>.a, <id>.b ...)
//   I <name> x,y x,y ; x,y ...   a picture: strokes separated by ';', points by blanks
use crate::icons::Strokes;
use std::collections::HashMap;
use std::sync::OnceLock;

pub(crate) struct Set {
    pub pictures: Vec<(String, Strokes)>,
    pub index: HashMap<String, usize>,
    /// (group name, the ids of its things)
    pub groups: Vec<(String, Vec<String>)>,
}

fn parse(text: &str) -> Set {
    let mut s = Set { pictures: vec![], index: HashMap::new(), groups: vec![] };
    for line in text.lines() {
        let line = line.trim();
        if let Some(g) = line.strip_prefix("G ") {
            s.groups.push((g.to_string(), vec![]));
        } else if let Some(t) = line.strip_prefix("T ") {
            if let Some(g) = s.groups.last_mut() {
                g.1.push(t.to_string());
            }
        } else if let Some(rest) = line.strip_prefix("I ") {
            let (name, body) = rest.split_once(' ').unwrap_or((rest, ""));
            let strokes: Strokes = body
                .split(';')
                .map(|st| {
                    st.split_whitespace()
                        .filter_map(|p| {
                            let (x, y) = p.split_once(',')?;
                            Some((x.parse::<f64>().ok()?, y.parse::<f64>().ok()?))
                        })
                        .collect::<Vec<_>>()
                })
                .filter(|st| st.len() >= 2)
                .collect();
            s.index.insert(name.to_string(), s.pictures.len());
            s.pictures.push((name.to_string(), strokes));
        }
    }
    s
}

pub(crate) fn set() -> &'static Set {
    static SET: OnceLock<Set> = OnceLock::new();
    SET.get_or_init(|| parse(include_str!("icons_set.txt")))
}
