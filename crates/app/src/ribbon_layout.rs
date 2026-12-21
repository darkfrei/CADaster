// where the buttons of the open tab stand: pure arithmetic (paint.rs draws, app.rs hit-tests).
// Inside a group the rows stand in their order: a large button takes a column of the full
// height, rows that follow each other with the size "row" stand three in a column, the same for
// "icon". Groups are 14 pixels apart. The default set (large buttons, plain captions) gives the
// places the ribbon had before sets came (0.0.42).
use crate::ribbon::{Captions, Size};
use crate::view::CHAR_W;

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
}

/// the height of the strip of the group names (Captions::Strip), and of the plain names
pub(crate) const CAPTION_H: f64 = 20.0;

impl Geo {
    /// the band the buttons stand in: top and bottom
    pub(crate) fn area(&self) -> (f64, f64) {
        match self.captions {
            Captions::Plain => (self.tabs + 4.0, self.bar - CAPTION_H),
            Captions::Strip => (self.tabs + 3.0, self.bar - CAPTION_H - 3.0),
            Captions::None => (self.tabs + 4.0, self.bar - 4.0),
        }
    }

    /// the height of one small row (three in the band)
    pub(crate) fn row_h(&self) -> f64 {
        let (top, bottom) = self.area();
        ((bottom - top) / 3.0).floor().max(1.0)
    }
}

/// what the layout needs to know of a button
pub(crate) struct Item<'a> {
    pub group: &'a str,
    pub label: &'a str,
    pub size: Size,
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
}

/// the width of a small button with its label (icon, gap, letters, margin)
pub(crate) fn row_w(label: &str) -> f64 {
    22.0 + (label.len() * CHAR_W) as f64 + 6.0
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
            x = close(&mut spans, x, g) + 14.0;
        }
        if i == 0 || items[i - 1].group != it.group {
            spans.push(Span { name: it.group.to_string(), from: x, to: x });
        }
        match it.size {
            Size::Large => {
                let w = ((it.label.len() * CHAR_W) as f64 + 14.0).max(g.min_w);
                spots.push(Spot { x, y: top, w, h: bottom - top });
                x += w + 2.0;
                i += 1;
            }
            size => {
                // up to three of the same size in this group make one column
                let n = items[i..].iter().take(3).take_while(|o| o.size == size && o.group == it.group).count().max(1);
                let w = match size {
                    Size::Icon => rh.max(20.0) + 2.0,
                    _ => items[i..i + n].iter().map(|o| row_w(o.label)).fold(0.0, f64::max),
                };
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
        let need = (s.name.len() * CHAR_W) as f64 + 12.0;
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
    match size {
        Size::Large => across && sy >= g.tabs && sy < g.bar,
        _ => across && sy >= spot.y && sy < spot.y + spot.h,
    }
}
