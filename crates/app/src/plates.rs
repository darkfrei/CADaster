// THE LOOK OF THE WINDOW in one place: what can be pressed STANDS OUT (a light line above, a dark line round it, its
// colour falls from light to dark), what is typed into LIES IN, groups are parted by an engraved line. Everything that is
// drawn over the view uses these helpers; no file mixes colours of its own.
//
// The table of the look: the colours are settings (colors.*, one value per theme, turned by the tint), the radii, the
// strength of the edges, the fall and the shadow are numbers.gui.look.* (gui_numbers.rs).
use crate::app::App;
use crate::icons_paint::mix;
use crate::view::Canvas;

pub(crate) type Area = (f64, f64, f64, f64);

/// how a thing that can be pressed is drawn
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Plate {
    /// a button
    Plain,
    /// a button under the mouse
    Over,
    /// it is on, or it is the main action
    On,
    OnOver,
    /// a tool or a mode that is on: a blue plate that does not shout
    Lit,
    LitOver,
    /// it cannot be used now
    Off,
    /// a tool of the ribbon at rest: hardly above its ground
    Rest,
}

/// what the look needs of the theme, once per thing that is drawn
#[derive(Clone, Copy)]
pub(crate) struct Relief {
    fall: f64,
    light: f64,
    dark: f64,
    under: f64,
    over: f64,
    day: bool,
}

impl Relief {
    /// how dark a line between two grounds is
    pub(crate) fn line(self) -> f64 {
        self.dark * 0.8
    }

    /// the light theme is on
    pub(crate) fn is_day(self) -> bool {
        self.day
    }

    /// how strong the light line beside a dark one is
    pub(crate) fn under_light(self) -> f64 {
        self.under
    }
}

const WHITE: u32 = 0xffffff;
const BLACK: u32 = 0;

impl App {
    pub(crate) fn relief(&self) -> Relief {
        match self.set.s("view.theme") == "light" {
            true => Relief { fall: gn!(look.day_fall), light: gn!(look.day_light_edge), dark: gn!(look.day_dark_edge), under: gn!(look.day_under_light), over: gn!(look.day_over), day: true },
            false => Relief { fall: gn!(look.fall), light: gn!(look.light_edge), dark: gn!(look.dark_edge), under: gn!(look.under_light), over: gn!(look.over), day: false },
        }
    }

    /// the colour of the ribbon at its top: the open tab goes over into it
    pub(crate) fn ribbon_top(&self) -> u32 {
        mix(self.col("ribbon"), WHITE, if self.relief().day { self.relief().light * 0.4 } else { gn!(look.ribbon_fall) })
    }

    /// the ground of the ribbon from y to y + h
    pub(crate) fn ribbon_paint(&self, c: &mut Canvas, y: f64, h: f64) {
        let low = mix(self.col("ribbon"), BLACK, if self.relief().day { gn!(look.day_fall) } else { gn!(look.ribbon_fall) * 3.0 });
        c.fall(0.0, y, self.size.0 as f64, h, [0.0; 4], self.ribbon_top(), low);
    }

    pub(crate) fn under_mouse(&self, (x, y, w, h): Area) -> bool {
        self.mouse.0 >= x && self.mouse.0 < x + w && self.mouse.1 >= y && self.mouse.1 < y + h
    }

    /// a button: on, or usable, and whether the mouse is on it
    pub(crate) fn plate_of(&self, b: Area, on: bool, usable: bool) -> Plate {
        match (on, usable, self.under_mouse(b)) {
            (true, _, false) => Plate::On,
            (true, _, true) => Plate::OnOver,
            (_, false, _) => Plate::Off,
            (_, _, true) => Plate::Over,
            _ => Plate::Plain,
        }
    }

    /// the colour in the middle of a plate that stands on this ground
    pub(crate) fn plate_ground(&self, kind: Plate, ground: u32) -> u32 {
        let r = self.relief();
        match kind {
            Plate::Plain => self.col("button"),
            Plate::Over => mix(self.col("button"), WHITE, r.over),
            Plate::On => self.col("highlight"),
            Plate::OnOver => mix(self.col("highlight"), WHITE, r.over),
            Plate::Lit => self.col("chosen"),
            Plate::LitOver => mix(self.col("chosen"), WHITE, r.over),
            Plate::Off => mix(self.col("button"), ground, gn!(look.off_fade)),
            Plate::Rest => mix(ground, WHITE, if r.day { r.over } else { gn!(look.rest) }),
        }
    }

    /// something that stands out of this ground
    pub(crate) fn plate_on(&self, c: &mut Canvas, b: Area, kind: Plate, ground: u32) {
        self.plate_cut(c, b, kind, ground, [gn!(look.plate_radius); 4]);
    }

    /// the same with a radius of its own for every corner (halves of a pair, tabs): upper left, upper right, lower right, lower left
    pub(crate) fn plate_cut(&self, c: &mut Canvas, (x, y, w, h): Area, kind: Plate, ground: u32, rad: [f64; 4]) {
        let r = self.relief();
        let body = self.plate_ground(kind, ground);
        let weak = match kind {
            Plate::Rest | Plate::Off => gn!(look.rest_edge),
            _ => 1.0,
        };
        let inner = rad.map(|v| (v - 1.0).max(0.0));
        let dark = mix(if kind == Plate::Plain || kind == Plate::Over { ground } else { mix(ground, body, 0.5) }, BLACK, r.dark * weak);
        let light = mix(body, WHITE, r.light * weak);
        c.fall(x, y, w, h, rad, dark, dark);
        c.fall(x + 1.0, y + 1.0, w - 2.0, h - 2.0, inner, light, light);
        let fall = r.fall * weak.max(0.5);
        let low = if r.day { 0.6 } else { 1.0 };
        c.fall(x + 1.0, y + 2.0, w - 2.0, h - 3.0, inner, mix(body, WHITE, if r.day { r.light * 0.4 * weak } else { fall * 0.6 }), mix(body, BLACK, fall * 1.4 * low));
    }

    /// a button of a panel with its word in the middle
    pub(crate) fn plate(&self, c: &mut Canvas, b: Area, text: &str, on: bool, usable: bool) {
        self.plate_word(c, b, text, self.plate_of(b, on, usable), self.col("panel"));
    }

    pub(crate) fn plate_word(&self, c: &mut Canvas, b: Area, text: &str, kind: Plate, ground: u32) {
        self.plate_on(c, b, kind, ground);
        let shown = crate::letters::fit_dots(text, b.2 - 6.0);
        c.letters_mid(b.0 + b.2 / 2.0, Self::line_in(b), &shown, self.word_on(kind));
    }

    /// the colour of a word on a plate
    pub(crate) fn word_on(&self, kind: Plate) -> u32 {
        match kind {
            Plate::Off => self.col("text_hidden"),
            Plate::On | Plate::OnOver => self.col("text_on"),
            _ => self.col("text"),
        }
    }

    /// where a line of letters stands in the middle of a box
    pub(crate) fn line_in(b: Area) -> isize {
        (b.1 + (b.3 - 16.0) / 2.0).round() as isize
    }

    /// something that lies in: a field; `cursor`: the next letter that is typed goes into it
    pub(crate) fn sunk(&self, c: &mut Canvas, (x, y, w, h): Area, cursor: bool) {
        let r = self.relief();
        let (field, ground, rad) = (self.col("text_box"), self.col("panel"), gn!(look.plate_radius));
        if cursor {
            let mark = self.col("active_mark");
            for k in 1..=2 {
                let out = k as f64;
                self.ring_veil(c, (x - out, y - out, w + 2.0 * out, h + 2.0 * out), mark, gn!(look.glow) / (k * k) as f64);
            }
            c.round(x, y, w, h, rad, mark);
            c.round(x + 1.0, y + 1.0, w - 2.0, h - 2.0, rad - 1.0, field);
            return;
        }
        c.veil(x + rad, y + h, w - 2.0 * rad, 1.0, WHITE, r.under);
        c.round(x, y, w, h, rad, mix(ground, BLACK, r.dark));
        c.round(x + 1.0, y + 1.0, w - 2.0, h - 2.0, rad - 1.0, field);
        // the upper edge throws a shadow into it
        c.veil(x + rad, y + 1.0, w - 2.0 * rad, 1.0, BLACK, r.dark * 0.5);
        c.veil(x + 1.0, y + 2.0, w - 2.0, 1.0, BLACK, r.dark * 0.2);
    }

    /// a box of rows that lies in, with a ground of its own
    pub(crate) fn sunk_in(&self, c: &mut Canvas, (x, y, w, h): Area, ground: u32) {
        let (r, rad) = (self.relief(), gn!(look.plate_radius));
        c.veil(x + rad, y + h, w - 2.0 * rad, 1.0, WHITE, r.under);
        c.round(x, y, w, h, rad, mix(self.col("panel"), BLACK, r.dark * 0.8));
        c.round(x + 1.0, y + 1.0, w - 2.0, h - 2.0, rad - 1.0, ground);
    }

    // one pixel round a box, seen through
    fn ring_veil(&self, c: &mut Canvas, (x, y, w, h): Area, color: u32, k: f64) {
        let r = gn!(look.plate_radius);
        c.veil(x + r, y, w - 2.0 * r, 1.0, color, k);
        c.veil(x + r, y + h - 1.0, w - 2.0 * r, 1.0, color, k);
        c.veil(x, y + r, 1.0, h - 2.0 * r, color, k);
        c.veil(x + w - 1.0, y + r, 1.0, h - 2.0 * r, color, k);
    }

    /// a field with its text; the end of a long one is seen
    pub(crate) fn field(&self, c: &mut Canvas, b: Area, text: &str, cursor: bool, color: u32) {
        self.sunk(c, b, cursor);
        let room = b.2 - 14.0;
        let shown = crate::letters::tail(text, room);
        let refused = cursor && self.pui.entry.refused;
        c.letters((b.0 + 7.0) as isize, Self::line_in(b), shown, if refused { self.col("handle_cut") } else { color });
        if refused {
            // (a number that was not taken)
            let red = self.col("handle_cut");
            for (x, y, w, h) in [(b.0, b.1, b.2, 2.0), (b.0, b.1 + b.3 - 2.0, b.2, 2.0), (b.0, b.1, 2.0, b.3), (b.0 + b.2 - 2.0, b.1, 2.0, b.3)] {
                c.rect(x, y, w, h, red);
            }
        }
        if cursor {
            c.rect((b.0 + 8.0 + crate::letters::wide(shown)).round().min(b.0 + b.2 - 4.0), b.1 + 4.0, 1.0, b.3 - 8.0, self.col("text"));
        }
    }

    /// a button that opens a list: its word at the left, the arrow at the right
    pub(crate) fn chooser(&self, c: &mut Canvas, b: Area, text: &str, cursor: bool) {
        self.plate_on(c, b, self.plate_of(b, false, true), self.col("panel"));
        if cursor {
            self.frame_mark(c, b);
        }
        c.letters((b.0 + 7.0) as isize, Self::line_in(b), &crate::letters::fit_dots(text, b.2 - 26.0), self.col("text"));
        self.wedge(c, b.0 + b.2 - 11.0, b.1 + b.3 / 2.0, 3.5, 'v', self.col("text_dim"));
    }

    /// the frame of the thing that takes the next input, when it is no field
    pub(crate) fn frame_mark(&self, c: &mut Canvas, (x, y, w, h): Area) {
        let (r, mark) = (gn!(look.plate_radius), self.col("active_mark"));
        c.rect(x + r, y, w - 2.0 * r, 1.0, mark);
        c.rect(x + r, y + h - 1.0, w - 2.0 * r, 1.0, mark);
        c.rect(x, y + r, 1.0, h - 2.0 * r, mark);
        c.rect(x + w - 1.0, y + r, 1.0, h - 2.0 * r, mark);
    }

    /// a small filled triangle: '^' up, 'v' down, '<' left, '>' right; r: half its long side
    pub(crate) fn wedge(&self, c: &mut Canvas, x: f64, y: f64, r: f64, way: char, color: u32) {
        let d = r * 0.55;
        let p = match way {
            '^' => [[x - r, y + d], [x + r, y + d], [x, y - d]],
            '<' => [[x + d, y - r], [x + d, y + r], [x - d, y]],
            '>' => [[x - d, y - r], [x - d, y + r], [x + d, y]],
            _ => [[x - r, y - d], [x + r, y - d], [x, y + d]],
        };
        c.triangle(p[0], p[1], p[2], color);
    }

    /// the two arrows that step a number: one box over the other, together the right end of a field
    pub(crate) fn stepper(&self, c: &mut Canvas, b: Area, up: bool) {
        let (r, ground) = (gn!(look.plate_radius), self.col("panel"));
        let rad = if up { [0.0, r, 0.0, 0.0] } else { [0.0, 0.0, r, 0.0] };
        self.plate_cut(c, b, self.plate_of(b, false, true), ground, rad);
        self.wedge(c, b.0 + b.2 / 2.0, (b.1 + b.3 / 2.0).round() + if up { 0.0 } else { 0.5 }, 3.5, if up { '^' } else { 'v' }, self.col("text"));
    }

    /// the small button beside a number field that puts the value used last time into it. `value`: that value, None: there is none yet
    /// (dimmed). What a press does is the panel's: it puts the value into its field
    pub(crate) fn recall(&self, c: &mut Canvas, b: Area, value: Option<f64>) {
        self.plate_on(c, b, self.plate_of(b, false, value.is_some()), self.col("panel"));
        let color = self.col(if value.is_some() { "text" } else { "text_hidden" });
        // most of a circle, run back, with its head at the upper left
        let (x, y, r) = ((b.0 + b.2 / 2.0).round(), (b.1 + b.3 / 2.0).round(), 4.5);
        let at = |k: usize| {
            let a = -2.6 + 4.9 * k as f64 / 12.0;
            [x + r * a.cos(), y + r * a.sin()]
        };
        (0..12).for_each(|k| self.stroke(c, at(k), at(k + 1), 1.4, color));
        let head = at(0);
        c.triangle([head[0] - 3.5, head[1] - 2.5], [head[0] + 2.5, head[1] + 2.8], [head[0] - 3.5, head[1] + 3.2], color);
    }

    /// what the tip of that button says
    pub(crate) fn recall_words(value: Option<f64>) -> String {
        value.map_or(String::from("last: none yet"), |v| format!("last: {}", crate::doc::short(v)))
    }

    /// a tick box, 14 high and wide
    pub(crate) fn tick(&self, c: &mut Canvas, x: f64, y: f64, on: bool, usable: bool) {
        let (r, side) = (gn!(look.tick_radius), 14.0);
        let (x, y) = (x.round(), y.round());
        if !on {
            let k = self.relief();
            c.veil(x + r, y + side, side - 2.0 * r, 1.0, WHITE, k.under);
            c.round(x, y, side, side, r, mix(self.col("panel"), BLACK, k.dark * if usable { 1.0 } else { 0.4 }));
            c.round(x + 1.0, y + 1.0, side - 2.0, side - 2.0, r - 1.0, if usable { self.col("text_box") } else { mix(self.col("text_box"), self.col("panel"), gn!(look.off_fade)) });
            return;
        }
        let kind = if usable { Plate::On } else { Plate::Off };
        self.plate_cut(c, (x, y, side, side), kind, self.col("panel"), [r; 4]);
        let p = [[x + 3.6, y + 7.2], [x + 6.1, y + 9.7], [x + 10.6, y + 4.4]];
        for s in p.windows(2) {
            self.stroke(c, s[0], s[1], 1.9, self.word_on(kind));
        }
    }

    /// a thick line with square ends
    pub(crate) fn stroke(&self, c: &mut Canvas, a: [f64; 2], b: [f64; 2], wide: f64, color: u32) {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dy).max(0.01);
        let (ux, uy) = (dx / l * wide / 2.0, dy / l * wide / 2.0);
        let q = [[a[0] - ux - uy, a[1] - uy + ux], [a[0] - ux + uy, a[1] - uy - ux], [b[0] + ux + uy, b[1] + uy - ux], [b[0] + ux - uy, b[1] + uy + ux]];
        c.triangle(q[0], q[1], q[2], color);
        c.triangle(q[0], q[2], q[3], color);
    }

    /// the cross of a button that closes
    pub(crate) fn cross(&self, c: &mut Canvas, x: f64, y: f64, r: f64, color: u32) {
        self.stroke(c, [x - r, y - r], [x + r, y + r], 1.5, color);
        self.stroke(c, [x - r, y + r], [x + r, y - r], 1.5, color);
    }

    /// the line between two pieces of a text that stand in one box
    pub(crate) fn divider(&self, c: &mut Canvas, x: f64, y: f64, h: f64) {
        c.rect(x.floor(), y, 1.0, h, mix(self.col("strip"), self.col("text_dim"), 0.55));
    }

    /// an engraved line across, and one down: a dark pixel, a light one after it
    pub(crate) fn groove(&self, c: &mut Canvas, x: f64, y: f64, w: f64) {
        let r = self.relief();
        c.veil(x, y, w, 1.0, BLACK, r.dark * 0.8);
        c.veil(x, y + 1.0, w, 1.0, WHITE, r.under);
    }

    pub(crate) fn groove_down(&self, c: &mut Canvas, x: f64, y: f64, h: f64) {
        let r = self.relief();
        c.veil(x, y, 1.0, h, BLACK, r.dark * 0.8);
        c.veil(x + 1.0, y, 1.0, h, WHITE, r.under);
    }

    /// the shadow under a thing that lies over the window
    pub(crate) fn shadow(&self, c: &mut Canvas, (x, y, w, h): Area) {
        let n = gn!(look.shadow).round() as i32;
        let far = f64::from(n);
        let (dark, down) = (gn!(look.shadow_dark) * if self.relief().day { 0.5 } else { 1.0 }, (far / 4.0).round());
        let (x, y) = (x.round(), y.round() + down);
        let k = |d: f64| dark * (1.0 - d / (far + 1.0)).max(0.0).powi(2);
        // what is seen of it beside the round corners and under the lower edge
        let round = gn!(look.window_radius) + 2.0;
        c.veil(x, y, w, round.min(h), BLACK, dark);
        c.veil(x, y + h - down - round, w, down + round, BLACK, dark);
        for i in 0..n {
            let d = f64::from(i);
            let s = k(d + 1.0);
            c.veil(x, y + h + d, w, 1.0, BLACK, s);
            c.veil(x - 1.0 - d, y, 1.0, h, BLACK, s);
            c.veil(x + w + d, y, 1.0, h, BLACK, s);
            for j in 0..n {
                let e = f64::from(j);
                let s = k((d + 1.0).hypot(e + 1.0));
                for px in [x - 1.0 - d, x + w + d] {
                    c.veil(px, y + h + e, 1.0, 1.0, BLACK, s);
                    c.veil(px, y - 1.0 - e, 1.0, 1.0, BLACK, s);
                }
            }
        }
    }

    /// a thing that lies over the window: shadow, frame, ground. head: the height of its title strip (0: none)
    pub(crate) fn window_box(&self, c: &mut Canvas, b: Area, head: f64) {
        self.window_framed(c, b, head, self.col("frame"));
    }

    pub(crate) fn window_framed(&self, c: &mut Canvas, (x, y, w, h): Area, head: f64, frame: u32) {
        let (r, rad) = (self.relief(), gn!(look.window_radius));
        self.shadow(c, (x - 2.0, y - 2.0, w + 4.0, h + 4.0));
        c.round(x - 2.0, y - 2.0, w + 4.0, h + 4.0, rad + 1.0, mix(self.col("panel"), BLACK, r.dark));
        c.round(x - 1.0, y - 1.0, w + 2.0, h + 2.0, rad, frame);
        c.round(x, y, w, h, rad - 1.0, self.col("panel"));
        if head > 0.0 {
            let strip = self.col("strip");
            c.fall(x, y, w, head, [rad - 1.0, rad - 1.0, 0.0, 0.0], mix(strip, WHITE, if r.day { r.light * 0.5 } else { gn!(look.ribbon_fall) }), strip);
            self.groove(c, x, y + head - 1.0, w);
        }
    }

    /// a box for words over the view, with a frame and round corners
    pub(crate) fn note_box(&self, c: &mut Canvas, (x, y, w, h): Area) {
        let rad = gn!(look.plate_radius) + 1.0;
        c.round(x - 1.0, y - 1.0, w + 2.0, h + 2.0, rad + 1.0, mix(self.col("strip"), BLACK, self.relief().dark));
        c.round(x, y, w, h, rad, self.col("frame"));
        c.round(x + 1.0, y + 1.0, w - 2.0, h - 2.0, rad - 1.0, self.col("strip"));
    }

    /// lines of words beside the mouse or under a button: kept inside the window. x y: where its corner should be
    pub(crate) fn tip_box(&self, c: &mut Canvas, x: f64, y: f64, text: &str, color: u32) {
        let (w, h) = (self.size.0 as f64, self.size.1 as f64);
        let lines = crate::letters::lines(text, (w - 24.0).max(60.0));
        let (wide, tall) = (crate::letters::widest(&lines).ceil() + 16.0, 16.0 * lines.len() as f64 + 8.0);
        let (x, y) = (x.min(w - wide - 4.0).max(4.0).round(), y.min(h - tall - 4.0).max(2.0).round());
        self.shadow(c, (x - 1.0, y - 1.0, wide + 2.0, tall + 2.0));
        self.note_box(c, (x, y, wide, tall));
        for (k, l) in lines.iter().enumerate() {
            c.letters(x as isize + 8, y as isize + 4 + 16 * k as isize, l, color);
        }
    }

    /// the bar of a row of a list: chosen, or under the mouse
    pub(crate) fn row_bar(&self, c: &mut Canvas, (x, y, w, h): Area, chosen: bool, ground: u32) {
        let r = self.relief();
        match chosen {
            true => {
                let blue = self.col("chosen");
                let blue = if self.under_mouse((x, y, w, h)) { mix(blue, WHITE, r.over * 0.6) } else { blue };
                c.fall(x, y, w, h, [0.0; 4], mix(blue, WHITE, if r.day { 0.25 } else { r.fall * 0.7 }), blue);
            }
            false => c.rect(x.round(), y.round(), w.round(), h.round(), self.row_ground(ground)),
        }
    }

    /// the ground of a row under the mouse
    pub(crate) fn row_ground(&self, ground: u32) -> u32 {
        let r = self.relief();
        if r.day { mix(ground, self.col("chosen"), 0.4) } else { mix(ground, WHITE, r.over * 0.8) }
    }

    /// a scroll bar standing in this place: how much is shown, from where (parts of the whole)
    pub(crate) fn scroll_bar(&self, c: &mut Canvas, (x, y, w, h): Area, part: f64, from: f64) {
        let r = self.relief();
        c.round(x, y, w, h, w / 2.0, mix(self.col("text_box"), self.col("panel"), 0.4));
        let len = (h * part.clamp(0.0, 1.0)).max(16.0).min(h);
        let at = (y + h * from.clamp(0.0, 1.0)).min(y + h - len);
        let bar = mix(self.col("button"), if r.day { BLACK } else { WHITE }, 0.22);
        c.round(x, at, w, len, w / 2.0, bar);
    }

    /// a tab: the open one is joined to what is under it. ground: the colour of the strip it stands in, below: what it is joined to
    pub(crate) fn tab_plate(&self, c: &mut Canvas, b: Area, open: bool, ground: u32, below: u32) {
        let (r, rad) = (self.relief(), gn!(look.tab_radius));
        let (x, y, w, h) = b;
        let (top, low) = match (open, self.under_mouse(b)) {
            (true, _) => (mix(below, WHITE, if r.day { r.light * 0.6 } else { r.fall }), below),
            (_, true) => (mix(below, WHITE, if r.day { 0.3 } else { r.fall * 0.5 }), mix(ground, below, 0.7)),
            _ => (mix(ground, below, 0.55), mix(ground, below, 0.12)),
        };
        let weak = if open { 1.0 } else { 0.6 };
        let round = [rad, rad, 0.0, 0.0];
        let dark = mix(ground, BLACK, r.dark * weak);
        c.fall(x, y, w, h, round, dark, dark);
        let light = mix(top, WHITE, r.light * weak);
        let inner = [rad - 1.0, rad - 1.0, 0.0, 0.0];
        c.fall(x + 1.0, y + 1.0, w - 2.0, h - 1.0, inner, light, light);
        c.fall(x + 1.0, y + 2.0, w - 2.0, h - 2.0, inner, top, low);
    }
}
