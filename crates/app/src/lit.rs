// WHAT LIGHTS UP SHOWS WHAT IT IS: the pieces of the open sketch under the mouse and when they are picked.
//
//   a real line, arc, circle   solid and thick                 colors.hover_edge        colors.selected
//   a helper one (auxiliary,   its own dashes, thick, in a
//   centre, endless)           colour no real line has         colors.helper_over       colors.helper_selected
//   a corner                   a square: hollow / filled       colors.point_over        colors.selected
//   a set size                 its number in a frame           colors.size_over         colors.selected
//   a region                   a plain fill (regions)          colors.region_over       colors.region (a pull: colors.region_add, colors.region_cut)
use crate::app::{dist, App, Sel};
use crate::doc::short;
use crate::view::{Canvas, CHAR_W};

impl App {
    /// a piece that is no edge of an outline: it keeps its dashes when it lights up
    pub(crate) fn is_helper(&self, t: Sel) -> bool {
        match t {
            Sel::Line(i) => self.sketch_doc().line_aux(i),
            Sel::Circle(i) => self.sketch_doc().circle_aux(i),
            Sel::Helper(_) => true,
            Sel::End(..) | Sel::Size(_) | Sel::Dia(_) | Sel::None => false,
        }
    }

    pub(crate) fn lit_color(&self, t: Sel, picked: bool) -> u32 {
        self.col(match (t, picked) {
            _ if self.is_helper(t) => if picked { "helper_selected" } else { "helper_over" },
            (_, true) => "selected",
            (Sel::End(..), _) => "point_over",
            (Sel::Size(_) | Sel::Dia(_), _) => "size_over",
            _ => "hover_edge",
        })
    }

    /// this piece lit: under the mouse, or picked
    pub(crate) fn lit_paint(&self, c: &mut Canvas, t: Sel, picked: bool) {
        let (d, color) = (self.sketch_doc(), self.lit_color(t, picked));
        match t {
            Sel::Line(i) if d.line_there(i) => match d.line_state(i) {
                0 => self.chain(c, &d.line_points(i), color, true),
                k => self.dash_chain(c, &d.line_points(i), color, k == 2, true),
            },
            Sel::Circle(i) if d.circle_there(i) => {
                let (o, r) = d.circle(i);
                match d.circle_state(i) {
                    0 => self.chain(c, &self.ring(o, r), color, true),
                    k => self.dash_chain(c, &self.ring(o, r), color, k == 2, true),
                }
            }
            Sel::Helper(n) => {
                if let Some(l) = d.helper(n) {
                    self.dash_chain(c, &self.helper_run(&l), color, crate::paint::is_axis(&l), true);
                }
            }
            Sel::End(i, end) if d.line_there(i) => {
                let q = self.px(if end { d.line(i).1 } else { d.line(i).0 });
                match picked {
                    true => c.rect(q[0] - 4.0, q[1] - 4.0, 8.0, 8.0, color),
                    false => frame(c, [q[0] - 6.0, q[1] - 6.0, 12.0, 12.0], color),
                }
            }
            Sel::Size(i) if d.line_there(i) => {
                let (a, b) = d.line(i);
                self.number_frame(c, d.line_middle(i), &short(dist(a, b)), color);
            }
            Sel::Dia(i) if d.circle_there(i) => {
                let (o, r) = d.circle(i);
                self.number_frame(c, o, &format!("D{}", short(r * 2.0)), color);
            }
            _ => {}
        }
    }

    // the number stays as it is written, with a frame round it
    fn number_frame(&self, c: &mut Canvas, at: [f64; 2], text: &str, color: u32) {
        let (q, wide) = (self.px(at), (text.len() * CHAR_W) as f64);
        frame(c, [q[0] - wide / 2.0 - 4.0, q[1] - 10.0, wide + 8.0, 20.0], color);
    }
}

// the border of a box, two pixels wide
fn frame(c: &mut Canvas, [x, y, w, h]: [f64; 4], color: u32) {
    for b in [[x, y, w, 2.0], [x, y + h - 2.0, w, 2.0], [x, y, 2.0, h], [x + w - 2.0, y, 2.0, h]] {
        c.rect(b[0], b[1], b[2], b[3], color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Mode;
    use crate::settings::Settings;

    // how many corners of the lists of the canvas have this colour (seen is what is drawn, whatever list it is in)
    fn painted(a: &App, color: u32) -> usize {
        let c = a.frame();
        let want = [16, 8, 0].map(|s| ((color >> s) & 255) as f32 / 255.0);
        [&c.lines, &c.over].iter().map(|l| l.chunks(6).filter(|p| p[3..6] == want).count()).sum()
    }

    #[test]
    fn a_real_and_a_helper_line_are_told_apart_when_lit() {
        for theme in ["dark", "light"] {
            let mut a = App::new(Settings::defaults());
            // line 0 real, line 1 auxiliary, line 2 a centre line, circle 0 real, circle 1 auxiliary, a helper line of the sketch
            a.script(&format!("set view.theme {theme}; size 1255 1000; ui sketch.xy; line from 5 40 to 45 40; line from 5 30 to 45 30 aux; line from 5 20 to 45 20 center; circle at 60 30 radius 8; circle at 80 30 radius 8 aux; len line 0 length 40; key v")).unwrap();
            a.mode = Mode::Sketch;
            let colors: Vec<u32> = ["hover_edge", "selected", "helper_over", "helper_selected", "point_over", "size_over", "region_over", "region", "sketch", "drawing", "helper_line", "helper_axis"].iter().map(|n| a.col(n)).collect();
            for (k, c) in colors.iter().enumerate() {
                assert!(!colors[..k].contains(c), "{theme}: two kinds in the colour {c:06x}");
            }
            let [over, selected, helper_over, helper_selected] = [colors[0], colors[1], colors[2], colors[3]];
            for (t, helper) in [(Sel::Line(0), false), (Sel::Line(1), true), (Sel::Line(2), true), (Sel::Circle(0), false), (Sel::Circle(1), true), (Sel::Helper(0), true)] {
                (a.hover_sel, a.sel) = (t, Sel::None);
                let (real, dashed) = (painted(&a, over), painted(&a, helper_over));
                // (the word beside the mouse has the colour of a real line)
                a.hover_sel = Sel::None;
                assert!(if helper { dashed > 6 } else { dashed == 0 && real > painted(&a, over) }, "{theme} {t:?}: {real} {dashed}");
                a.sel = t;
                let (real, dashed) = (painted(&a, selected), painted(&a, helper_selected));
                assert!(if helper { dashed > 6 && real == 0 } else { dashed == 0 && real > 0 }, "{theme} {t:?} picked: {real} {dashed}");
            }
            // a corner and a size have their own form and colour
            for (t, name) in [(Sel::End(0, false), "point_over"), (Sel::Size(0), "size_over")] {
                (a.hover_sel, a.sel) = (Sel::None, Sel::None);
                let plain = painted(&a, a.col(name));
                a.hover_sel = t;
                assert_eq!(painted(&a, a.col(name)), plain + 24, "{theme} {t:?}");
            }
        }
    }
}
