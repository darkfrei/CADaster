//! THE THINGS OF A PANEL BY NAME (finder.rs, the calls of `ui`): the buttons, tabs, fields and list lines of the tool panel that
//! is open, of the small panel of a drawing tool and of Mirror. Every panel says its own (`Panel::named`); here they are put
//! together with what all panels have: OK, Cancel and Help in the head. A lesson names them, so it needs no pixel.
use crate::app::{App, Tool};
use crate::forms::{mode_tabs, TAB_H};
use crate::panels;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Kind {
    Button,
    Tab,
    Field,
    Line,
}

pub(crate) struct Named {
    pub kind: Kind,
    pub name: String,
    /// x, y, width, height where it lies now
    pub rect: [f64; 4],
    /// why it cannot be pressed now
    pub off: Option<&'static str>,
    /// it is scrolled out of the list: what `Panel::reveal` is given to bring it into sight
    pub hidden: Option<usize>,
    /// it is the tab or the choice that is taken now: a lesson does not press it again (show_already.rs)
    pub on: bool,
}

impl Named {
    pub(crate) fn new(kind: Kind, name: impl Into<String>, rect: (f64, f64, f64, f64)) -> Named {
        Named { kind, name: name.into(), rect: [rect.0, rect.1, rect.2, rect.3], off: None, hidden: None, on: false }
    }

    /// is it meant by these words: the case is free, the unit behind the name of a field may be left out
    pub(crate) fn is(&self, words: &str) -> bool {
        let bare = |s: &str| {
            let s = crate::spelling::american(&s.trim().to_lowercase()).into_owned();
            [" mm", " deg", " (mm)", " (deg)"].iter().find_map(|u| s.strip_suffix(u).map(str::to_string)).unwrap_or(s)
        };
        bare(&self.name) == bare(words) || self.name.eq_ignore_ascii_case(words.trim())
    }
}

/// the tabs of a row of tabs (`tabs_paint`)
pub(crate) fn tabs(x: f64, y: f64, names: &[&str], now: Option<usize>) -> Vec<Named> {
    let one = |(k, (b, n)): (usize, (&(f64, f64, f64), &&str))| Named { on: now == Some(k), ..Named::new(Kind::Tab, *n, (b.0, b.1, b.2, TAB_H)) };
    mode_tabs(x, y, names).0.iter().zip(names).enumerate().map(one).collect()
}

impl App {
    /// all that has a name at the right edge now
    pub(crate) fn named(&self) -> Vec<Named> {
        let mut all = vec![];
        if let Some(p) = panels::now(self).filter(|p| (p.tall)(self).is_some()) {
            let (x, y) = panels::corner(self);
            for b in App::head_boxes(x, y, gn!(panel.width) - 2.0) {
                let name = match b.4 {
                    "ok" => "OK",
                    "cancel" => "Cancel",
                    _ => "Help",
                };
                all.push(Named::new(Kind::Button, name, (b.0, b.1, b.2, b.3)));
            }
            all.extend((p.named)(self));
        }
        if let Some((_, names, way)) = self.ways() {
            let (x, y, tall) = self.way_box(&names);
            // (a way of a tool that has something begun: its tab clicked again is a click that may do something)
            all.extend(tabs(x, y + 27.0, &names, Some(way).filter(|_| self.hands_empty())));
            if self.tool == Tool::Line {
                for (bx, by, wide, _, word, on) in self.line_buttons(x, y + tall - 46.0) {
                    let mut n = Named::new(Kind::Button, word.to_string(), (bx, by, wide, 20.0));
                    n.off = (!on).then_some("it is dimmed now");
                    all.push(n);
                }
            }
        }
        all.extend(self.kind_named());
        if let Some((x, y, _)) = self.mirror_box() {
            all.extend(tabs(x, y + 27.0, &crate::mirror_tool::STEPS, Some(usize::from(self.mirror_line))));
            all.extend(self.mirror_buttons().into_iter().map(|(bx, by, wide, word, on)| Named { on, ..Named::new(Kind::Button, word, (bx, by, wide, 20.0)) }));
        }
        all
    }

    /// the name of the panel that is open, in words
    pub(crate) fn panel_words(&self) -> String {
        match panels::title(self) {
            Some((title, _)) => title,
            None => match self.ways() {
                Some((title, ..)) => title.to_string(),
                None if self.mirror_box().is_some() => String::from("Mirror"),
                None if self.round_box().is_some() => String::from("Fillet"),
                None => String::new(),
            },
        }
    }

    /// what is open and which names it has: the end of every refusal about a name
    pub(crate) fn open_words(&self) -> String {
        let all = self.named();
        if all.is_empty() {
            return String::from("no panel is open");
        }
        let list = |k: Kind, word: &str| {
            let names: Vec<&str> = all.iter().filter(|n| n.kind == k).map(|n| n.name.as_str()).collect();
            let more = names.len().saturating_sub(40);
            let tail = if more > 0 { format!(" and {more} more") } else { String::new() };
            if names.is_empty() { String::new() } else { format!("; {word}: {}{tail}", names[..names.len() - more].join(", ")) }
        };
        format!("the panel {} is open{}{}{}{}", self.panel_words(), list(Kind::Button, "buttons"), list(Kind::Tab, "tabs"), list(Kind::Field, "fields"), list(Kind::Line, "lines"))
    }
}
