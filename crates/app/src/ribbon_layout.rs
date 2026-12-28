// where the buttons of the open tab stand and where their pictures go: pure arithmetic
// (paint.rs draws, app.rs hit-tests). Inside a group the rows stand in their order: a full
// button takes a column of the full height, third buttons that follow each other (with label,
// or without) stand three in a column. Groups are 14 pixels apart. The icon takes all the room
// its button has: a full button with a label has the label at the bottom with a small padding
// and the icon above it; without a label the icon fills the button. A button with a corner menu
// is a little wider: its arrow stands at the bottom right (the right end of a third button).
use crate::ribbon::{Captions, Size};
use crate::letters::wide;

/// the measures of the ribbon
#[derive(Clone, Copy, Debug)]
pub(crate) struct Geo {
    /// height of the tab strip
    pub tabs: f64,
    /// height of the whole ribbon (tabs included)
    pub bar: f64,
    pub captions: Captions,
    /// the smallest width of a large button
    pub min_w: f64,
    /// the most a picture of a full button with a label and of a third button may take
    pub icons: [f64; 2],
    /// the close style of the set direct: smaller gaps between groups, less room around
    /// labels (SetLook::compact)
    pub compact: bool,
}

/// the height of the strip of the group names (Captions::Strip), and of the plain names
#[allow(dead_code)]
pub(crate) const CAPTION_H: f64 = crate::gui_numbers::default::ribbon::names;
/// the height of the letters of a label (the glyphs are 16 high, their ink is in rows 1 to 13)
#[allow(dead_code)]
pub(crate) const LETTER_H: f64 = crate::gui_numbers::default::ribbon::lettered;
/// the room the corner arrow of a menu takes at the right of a button
#[allow(dead_code)]
pub(crate) const ARROW_W: f64 = crate::gui_numbers::default::ribbon::arrow;
/// the width of the corner box of a group (at the right end of its caption)
#[allow(dead_code)]
pub(crate) const CORNER_W: f64 = crate::gui_numbers::default::ribbon::corner;

impl Geo {
    /// the band the buttons stand in: top and bottom
    pub(crate) fn area(&self) -> (f64, f64) {
        match self.captions {
            Captions::Plain => (self.tabs + 4.0, self.bar - gn!(ribbon.names) - 6.0),
            Captions::Strip => (self.tabs + 3.0, self.bar - gn!(ribbon.names) - 3.0),
            Captions::None => (self.tabs + 4.0, self.bar - 4.0),
        }
    }

    /// the height of one small row (three in the band)
    pub(crate) fn row_h(&self) -> f64 {
        let (top, bottom) = self.area();
        ((bottom - top) / 3.0).floor().max(1.0)
    }

    /// the side of the icon of a full button (with or without the label under it)
    pub(crate) fn big_icon(&self, label: bool) -> f64 {
        let (top, bottom) = self.area();
        let h = bottom - top;
        match label {
            true => (h - gn!(ribbon.lettered) - 6.0).floor().min(self.icons[0]).max(16.0),
            false => (h - 4.0).floor().max(16.0),
        }
    }

    /// the side of the icon of a third button: the row minus a small padding
    pub(crate) fn small_icon(&self) -> f64 {
        (self.row_h() - 2.0).min(self.icons[1]).max(10.0)
    }

    /// the room between two groups (the line between them stands in its middle)
    pub(crate) fn gap(&self) -> f64 {
        if self.compact { 8.0 } else { 14.0 }
    }

    /// the room the corner arrow of a menu takes
    pub(crate) fn arrow_w(&self) -> f64 {
        if self.compact { 7.0 } else { gn!(ribbon.arrow) }
    }

    // the room beside the label of a full button (both sides together)
    fn large_pad(&self) -> f64 {
        if self.compact { 8.0 } else { 14.0 }
    }
}

/// what the layout needs to know of a button
pub(crate) struct Item<'a> {
    pub group: &'a str,
    pub label: &'a str,
    pub size: Size,
    /// the button has a corner menu
    pub menu: bool,
    /// its group has a corner box (the same for every row of the group)
    pub corner: bool,
}

/// the place of a button
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Spot {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// a group: its name and the room it takes from left to right
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Span {
    pub name: String,
    pub from: f64,
    pub to: f64,
    /// the group has a corner box at the right end of its caption
    pub corner: bool,
}

/// the width of a third button with its label (padding, icon, gap, letters, margin)
pub(crate) fn row_w(label: &str, g: &Geo) -> f64 {
    match g.compact {
        true => (3.0 + g.small_icon() + 4.0 + wide(label) + 4.0).ceil(),
        false => (3.0 + g.small_icon() + 5.0 + wide(label) + 6.0).ceil(),
    }
}

/// the label of a full button in two lines (a compact set, a label with a space that is wider
/// than the icon): the two lines, split at the space nearest the middle. The icon is smaller then
pub(crate) fn two_lines<'a>(label: &'a str, g: &Geo, menu: bool) -> Option<(&'a str, &'a str)> {
    let arrow = if menu { g.arrow_w() } else { 0.0 };
    if !g.compact || wide(label) + g.large_pad() + arrow <= g.big_icon(true) + 8.0 {
        return None;
    }
    let mid = label.len() / 2;
    let at = label.char_indices().filter(|(_, c)| *c == ' ').map(|(i, _)| i).min_by_key(|i| i.abs_diff(mid))?;
    Some((&label[..at], &label[at + 1..]))
}

/// the width of a button
fn width(it: &Item, g: &Geo) -> f64 {
    let arrow = if it.menu { g.arrow_w() } else { 0.0 };
    let text = match two_lines(it.label, g, it.menu) {
        Some((a, b)) => wide(a).max(wide(b)),
        None => wide(it.label),
    };
    match it.size {
        Size::Large => (text + g.large_pad() + arrow).ceil().max(g.min_w).max(g.big_icon(true) + 8.0),
        Size::Tall => g.big_icon(false) + 6.0 + arrow,
        Size::Row => row_w(it.label, g) + arrow,
        Size::Icon => g.row_h().max(20.0) + 2.0 + arrow,
    }
}

/// the places of the buttons (in the order of `items`) and the groups
pub(crate) fn place(items: &[Item], g: &Geo) -> (Vec<Spot>, Vec<Span>) {
    let (top, bottom) = g.area();
    let rh = g.row_h();
    let mut spots: Vec<Spot> = Vec::with_capacity(items.len());
    let mut spans: Vec<Span> = vec![];
    let mut x = 8.0;
    let mut i = 0;
    while i < items.len() {
        let it = &items[i];
        if i > 0 && items[i - 1].group != it.group {
            x = close(&mut spans, x, g) + g.gap();
        }
        if i == 0 || items[i - 1].group != it.group {
            spans.push(Span { name: it.group.to_string(), from: x, to: x, corner: it.corner });
        }
        match it.size {
            Size::Large | Size::Tall => {
                let w = width(it, g);
                spots.push(Spot { x, y: top, w, h: bottom - top });
                x += w + 2.0;
                i += 1;
            }
            size => {
                // up to three of the same size in this group make one column
                let n = items[i..].iter().take(3).take_while(|o| o.size == size && o.group == it.group).count().max(1);
                let w = items[i..i + n].iter().map(|o| width(o, g)).fold(0.0, f64::max);
                for k in 0..n {
                    spots.push(Spot { x, y: top + k as f64 * rh, w, h: rh });
                }
                x += w + 2.0;
                i += n;
            }
        }
        if let Some(s) = spans.last_mut() {
            s.to = x - 2.0;
        }
    }
    if !items.is_empty() {
        close(&mut spans, x, g);
    }
    (spots, spans)
}

// the end of a group: with captions in a strip the group is at least as wide as its name.
// Returns the x where the next group may start (before the 14 pixels between groups)
fn close(spans: &mut [Span], x: f64, g: &Geo) -> f64 {
    let Some(s) = spans.last_mut() else { return x };
    if g.captions == Captions::Strip {
        let corner = if s.corner { gn!(ribbon.corner) } else { 0.0 };
        let need = wide(&s.name).ceil() + if s.corner { 2.0 + corner } else { 12.0 };
        if s.to - s.from < need {
            s.to = s.from + need;
        }
        return s.to + 2.0;
    }
    x
}

/// is the point on a button at this spot (a large button takes the whole height under the tabs)
pub(crate) fn hit(spot: &Spot, size: Size, g: &Geo, sx: f64, sy: f64) -> bool {
    let across = sx >= spot.x && sx < spot.x + spot.w;
    match size.full() {
        true => across && sy >= g.tabs && sy < g.bar,
        false => across && sy >= spot.y && sy < spot.y + spot.h,
    }
}

/// the box of the corner arrow of a button that has a menu: x, y, w, h
pub(crate) fn arrow_box(spot: &Spot, size: Size, g: &Geo) -> (f64, f64, f64, f64) {
    let aw = g.arrow_w();
    match size.full() {
        true => (spot.x + spot.w - aw - 3.0, spot.y + spot.h - gn!(ribbon.lettered) - 2.0, aw + 3.0, gn!(ribbon.lettered) + 2.0),
        false => (spot.x + spot.w - aw - 1.0, spot.y, aw + 1.0, spot.h),
    }
}

/// the corner box of a group: at the right end of its caption (x, y, w, h); None: the group
/// has no corner or the set writes no captions
pub(crate) fn corner_box(span: &Span, g: &Geo) -> Option<(f64, f64, f64, f64)> {
    if !span.corner || g.captions == Captions::None {
        return None;
    }
    let h = 13.0;
    Some((span.to - gn!(ribbon.corner) + 2.0, g.bar - gn!(ribbon.names) + ((gn!(ribbon.names) - h) / 2.0).floor() - 1.0, gn!(ribbon.corner), h))
}

/// the group whose corner box is under the point
pub(crate) fn corner_hit<'a>(spans: &'a [Span], g: &Geo, sx: f64, sy: f64) -> Option<&'a Span> {
    spans.iter().find(|s| corner_box(s, g).is_some_and(|(x, y, w, h)| sx >= x - 1.0 && sx < x + w + 1.0 && sy >= y - 1.0 && sy < y + h + 2.0))
}

/// is the point on the corner arrow of a button with a menu (it opens the menu; the rest of
/// the button runs the button). A full button's arrow reaches down to the bottom of the ribbon
pub(crate) fn arrow_hit(spot: &Spot, size: Size, g: &Geo, sx: f64, sy: f64) -> bool {
    let (x, y, w, h) = arrow_box(spot, size, g);
    let bottom = if size.full() { g.bar } else { y + h };
    sx >= x && sx < x + w && sy >= y && sy < bottom.max(y + h) && hit(spot, size, g, sx, sy)
}

/// where the icon of a button stands: x, y and its side
pub(crate) fn icon_box(spot: &Spot, size: Size, g: &Geo, menu: bool) -> (f64, f64, f64) {
    icon_box_of(spot, size, g, menu, "")
}

/// the same for a button with this label (a label in two lines leaves a smaller icon)
pub(crate) fn icon_box_of(spot: &Spot, size: Size, g: &Geo, menu: bool, label: &str) -> (f64, f64, f64) {
    let arrow = if menu { g.arrow_w() } else { 0.0 };
    match size {
        Size::Large => {
            let s = match size == Size::Large && two_lines(label, g, menu).is_some() {
                true => g.big_icon(true) - gn!(ribbon.lettered),
                false => g.big_icon(true),
            };
            // (in the middle of the room over the letters)
            let over = spot.h - gn!(ribbon.lettered) * if two_lines(label, g, menu).is_some() { 2.0 } else { 1.0 } - 1.0;
            ((spot.x + (spot.w - s) / 2.0).floor(), spot.y + ((over - s) / 2.0).max(1.0).floor(), s)
        }
        Size::Tall => {
            let s = g.big_icon(false);
            ((spot.x + (spot.w - arrow - s) / 2.0).floor(), spot.y + 2.0, s)
        }
        Size::Row => {
            let s = g.small_icon();
            (spot.x + 3.0, spot.y + ((spot.h - s) / 2.0).floor(), s)
        }
        Size::Icon => {
            let s = g.small_icon();
            ((spot.x + (spot.w - arrow - s) / 2.0).floor(), spot.y + ((spot.h - s) / 2.0).floor(), s)
        }
    }
}
