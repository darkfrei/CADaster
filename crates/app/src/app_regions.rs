// choosing regions with the mouse while a tool that takes them is open (extrude, make,
// sheet.plate): the region under the mouse is lit, a click takes it or drops it, the taken
// ones are hatched and the preview body follows. The first click starts an explicit choice;
// before it the regions the old rule takes are shown as taken. The command that is written
// carries `regions ...` only when the choice differs from that rule (Doc::region_words).
// A child module of app.rs: it uses the panel functions of the App.
use super::*;
use crate::regions::Piece;
use crate::view::Canvas;

impl App {
    /// a tool that takes regions is open
    pub(crate) fn region_tool(&self) -> bool {
        match self.pull() {
            Some(p) if p.how == How::Pull => self.pull_rows.is_empty() && !self.doc().has_profile(),
            Some(p) if p.how == How::Sheet => !self.doc().has_profile(),
            _ => false,
        }
    }

    /// the mouse moved over the sketch: the region under it; true when that changed
    pub(crate) fn region_moved(&mut self, sx: f64, sy: f64) -> bool {
        if !self.region_tool() || self.project.at() >= self.project.nodes.len() {
            return false;
        }
        let id = if self.in_panel(sx, sy) { None } else { self.on_sketch(sx, sy).and_then(|q| self.doc().region_at(q)) };
        self.project.doc_mut().set_region_hover(id)
    }

    /// a click on a region takes it or drops it; true: the click was used
    pub(crate) fn region_press(&mut self, sx: f64, sy: f64) -> bool {
        if !self.region_tool() || self.in_panel(sx, sy) {
            return false;
        }
        let Some(id) = self.on_sketch(sx, sy).and_then(|q| self.doc().region_at(q)) else { return false };
        let mut taken = self.doc().taken_region_ids();
        match taken.iter().position(|t| *t == id) {
            Some(k) => {
                taken.remove(k);
            }
            None => taken.push(id.clone()),
        }
        let check = self.doc().check_regions(&taken);
        let _ = self.project.doc_mut().preview_regions(Some(taken.clone()));
        if let Some(p) = self.pull() {
            // the preview body follows; at height 0 there is no body yet
            self.pull_try(p);
        }
        let list = if taken.is_empty() { String::from("none") } else { taken.join(", ") };
        self.note = match check {
            Ok(()) if !self.note.starts_with('!') => format!("regions taken: {list} (a click on a region takes or drops it); {}", self.note),
            Ok(()) => format!("regions taken: {list}; {}", self.note),
            Err(e) => format!("! regions taken: {list}: {e}"),
        };
        true
    }

    /// the regions of the open sketch while such a tool is open: taken ones hatched, the
    /// one under the mouse outlined and hatched in another color, every id at its region
    pub(crate) fn regions_paint(&self, c: &mut Canvas) {
        // the regions of a hidden sketch are as hidden as its lines
        if !self.region_tool() || self.project.at() >= self.project.nodes.len() || !self.project.visible(self.project.at()) {
            return;
        }
        let d = self.doc();
        let taken = d.taken_region_ids();
        let hover = d.region_hover();
        let (w, h) = self.size;
        let k = self.view.scale(w, h).max(1e-9);
        let gap = 7.0 / k;
        for id in d.region_ids() {
            let on = taken.contains(&id);
            let lit = hover.as_deref() == Some(id.as_str());
            let walks = d.region_walks(&id);
            let Some(outer) = walks.first() else { continue };
            // the one under the mouse is a mark of the mouse: on top of everything
            let plane = c.on;
            if lit {
                c.on = None;
            }
            let color = if lit { self.col("hover_face") } else { self.col("preview") };
            if on || lit {
                let refs: Vec<&[Piece]> = walks.iter().map(|x| x.as_slice()).collect();
                let bb = crate::regions::walk_bbox(outer);
                let n = ((bb[3] - bb[1]) / gap).floor().clamp(0.0, 400.0) as usize;
                // the hatch lies on a fixed grid of the sketch, so it does not swim
                let y0 = (bb[1] / gap).ceil() * gap;
                for i in 0..=n {
                    let y = y0 + i as f64 * gap + 1e-7;
                    if y > bb[3] {
                        break;
                    }
                    for s in crate::regions::spans(&refs, y) {
                        c.line(self.px([s[0], y]), self.px([s[1], y]), color, None, false);
                    }
                }
            }
            if lit {
                for wk in &walks {
                    for p in wk {
                        let pts = p.points(0.05);
                        for s in pts.windows(2) {
                            c.line(self.px(s[0]), self.px(s[1]), color, None, true);
                        }
                    }
                }
            }
            let q = self.px(d.region_inside(&id));
            let mark = if on { format!("{id}*") } else { id.clone() };
            if let Some(s) = &mut c.on {
                s.at = q;
            }
            c.text(q[0] as isize - (mark.len() * crate::view::CHAR_W / 2) as isize, q[1] as isize - 8, &mark, if on || lit { color } else { self.col("text_dim") });
            c.on = plane;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::app::App;
    use crate::settings::Settings;
    use std::f64::consts::PI;

    fn app(script: &str) -> App {
        let mut a = App::new(Settings::defaults());
        a.script(&format!("size 1000 700; {script}")).unwrap();
        a
    }

    fn vol(a: &App) -> f64 {
        a.part_doc().part.as_ref().map_or(0.0, |p| p.volume)
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-6 * (1.0 + b.abs())
    }

    // a click on the screen where the region with this id lies
    fn click_region(a: &mut App, id: &str) {
        // away from the middle of the sketch, where the pull arrow stands
        let p = if id == "2" { [50.0, 37.0] } else { a.doc().region_inside(id) };
        let p = if id == "1" { [8.0, 8.0] } else { p };
        assert_eq!(a.doc().region_at(p).as_deref(), Some(id));
        let q = a.px(p);
        a.script(&format!("click {} {}", q[0], q[1])).unwrap();
    }

    #[test]
    fn extrude_regions_volumes() {
        let base = "rect from 0 0 to 100 60; circle at 50 30 radius 10";
        for (take, want) in [("1", (6000.0 - 100.0 * PI) * 10.0), ("2", 100.0 * PI * 10.0), ("1,2", 60000.0), ("2,1", 60000.0)] {
            let a = app(&format!("{base}; extrude height 10 regions {take}"));
            assert!(near(vol(&a), want), "regions {take}: {} != {want}", vol(&a));
        }
        // the plus: the bar and the lower arm; every arm without the middle is refused (it
        // would be four pieces touching at corners: the kernel refuses that outline)
        let plus = "rect from -50 -10 to 50 10; rect from -10 -50 to 10 50";
        let a = app(&format!("{plus}; extrude height 10 regions 1,2"));
        assert!(near(vol(&a), 28000.0));
        let a = app(&format!("{plus}; extrude height 10 regions 1.1,1.3"));
        assert!(a.note.starts_with('!') && a.note.contains("2 separate pieces"), "{}", a.note);
        // two circles: the lens and a crescent, by formula
        let (r, d) = (10.0f64, 10.0f64);
        let lens = 2.0 * r * r * (d / (2.0 * r)).acos() - d / 2.0 * (4.0 * r * r - d * d).sqrt();
        let circles = "circle at 0 0 radius 10; circle at 10 0 radius 10";
        let a = app(&format!("{circles}; extrude height 5 regions 1.2"));
        assert!(near(vol(&a), 5.0 * lens), "{}", vol(&a));
        let a = app(&format!("{circles}; extrude height 5 regions 2"));
        assert!(near(vol(&a), 5.0 * (PI * r * r - lens)));
        let a = app(&format!("{circles}; extrude height 5 regions 1,2"));
        assert!(near(vol(&a), 5.0 * (2.0 * PI * r * r - lens)));
        // a line through a rectangle: two regions
        let a = app("rect from 0 0 to 100 60; chain points 30 -10 30 70; extrude height 2 regions 1.2");
        assert!(near(vol(&a), 2.0 * 4200.0), "{}", vol(&a));
        // a cut on a face with a lens
        let a = app("rect from -20 -20 to 30 20; extrude height 10; sketch cut on 1 face top; circle at 0 0 radius 10; circle at 10 0 radius 10; extrude height 3 cut regions 1.2");
        assert!(near(vol(&a), 50.0 * 40.0 * 10.0 - 3.0 * lens), "{}", vol(&a));
        // sheet.plate and twist with a crescent; a draft angle on arcs is refused in words
        let a = app(&format!("{circles}; sheet.plate thickness 2 radius 2 k 0.33 regions 2"));
        assert!(near(vol(&a), 2.0 * (PI * r * r - lens)), "{} {}", vol(&a), a.note);
        let a = app(&format!("{circles}; extrude height 5 regions 2 twist 30"));
        assert!(near(vol(&a), 5.0 * (PI * r * r - lens)));
        let a = app(&format!("{circles}; extrude height 5 regions 2 angle 5"));
        assert!(a.note.contains("draft angle on an outline with arcs"), "{}", a.note);
        // revolve: a region of lines, and one with arcs (half a disc cut off a disc beside the axis)
        let a = app("rect from 10 0 to 20 10; chain points 15 -5 15 15; revolve regions 1.2");
        assert!(near(vol(&a), 2.0 * PI * 17.5 * 50.0), "{}", vol(&a));
        let a = app("circle at 10 0 radius 3; chain points 10 -5 10 5; revolve regions 1.2");
        assert!(near(vol(&a), 2.0 * PI * (10.0 + 4.0 / PI) * 4.5 * PI), "{} {}", vol(&a), a.note);
    }

    #[test]
    fn log_keeps_points_and_replays() {
        let mut a = app("rect from 0 0 to 100 60; circle at 50 30 radius 10; extrude height 10 regions 2");
        let log = a.project.recipe().to_vec();
        let last = log.last().unwrap().clone();
        assert!(last.starts_with("extrude height 10 regions at 50 "), "{last}");
        // the log alone gives the same body
        let b = app(&log.join("; "));
        assert!(near(vol(&b), vol(&a)));
        // a point in no region is refused and named
        a.script("extrude height 10 regions at 500 500").unwrap();
        assert!(a.note.contains("no closed region at 500 500"), "{}", a.note);
        // the history of a part follows its region when its lines change; ids stay
        let mut d = crate::doc::Doc::new("p", crate::model::WORLD, "XY");
        let is = |d: &crate::doc::Doc| assert!(near(d.part.as_ref().unwrap().volume, (6000.0 - 100.0 * PI) * 10.0));
        for l in ["rect from 0 0 to 100 60", "circle at 50 30 radius 10", "extrude height 10 regions 1", "movecircle circle 0 by 10 5", "rect from 200 0 to 210 10", "chain points 20 -10 20 70"] {
            d.run(l).unwrap();
            if d.part.is_some() {
                is(&d);
            }
        }
        d.run("undo").unwrap();
        is(&d);
        // a sketch that changes after the pull: the ids stay in it, the part does not change
        let mut a = app("rect from 0 0 to 100 60; circle at 50 30 radius 10; extrude height 10 regions 1; movecircle circle 0 by 10 5");
        assert!(near(vol(&a), (6000.0 - 100.0 * PI) * 10.0));
        assert_eq!(a.doc().region_ids().len(), 2);
        a.script("rect from 200 0 to 210 10").unwrap();
        assert!(near(vol(&a), (6000.0 - 100.0 * PI) * 10.0));
        assert!(a.doc().region_ids().contains(&String::from("3")));
        // a line cuts region 1: its pieces 1.1 and 1.2 are both taken
        a.script("chain points 20 -10 20 70").unwrap();
        assert!(near(vol(&a), (6000.0 - 100.0 * PI) * 10.0), "{}", a.note);
        let mut ids = a.doc().region_ids();
        ids.sort();
        assert_eq!(ids, vec!["1.1", "1.2", "2", "3"]);
        // undo replays the log: the same
        a.script("undo").unwrap();
        assert!(near(vol(&a), (6000.0 - 100.0 * PI) * 10.0));
        // the listing is not a step of the log
        let n = a.project.recipe().len();
        a.script("regions").unwrap();
        assert!(a.note.contains("taken by default"), "{}", a.note);
        assert_eq!(a.project.recipe().len(), n);
    }

    #[test]
    fn make_regions() {
        let a = app("newsketch name S; circle at 0 0 radius 10; circle at 10 0 radius 10; make height 5 regions 1.2; make height 5 regions 1.1,2");
        let vols: Vec<f64> = a.project.nodes.iter().filter_map(|n| match &n.kind {
            crate::project::Kind::Part(d) => d.part.as_ref().map(|p| p.volume),
            _ => None,
        }).collect();
        let (r, d) = (10.0f64, 10.0f64);
        let lens = 2.0 * r * r * (d / (2.0 * r)).acos() - d / 2.0 * (4.0 * r * r - d * d).sqrt();
        assert_eq!(vols.len(), 3, "{vols:?}");
        assert!(near(vols[0], 5.0 * lens));
        assert!(near(vols[1], 5.0 * (PI * r * r - lens)) && near(vols[2], 5.0 * (PI * r * r - lens)));
    }

    #[test]
    fn window_choice() {
        let mut a = app("rect from 0 0 to 100 60; circle at 50 30 radius 10; key e");
        assert!(a.pull().is_some() && a.region_tool());
        assert_eq!(a.doc().taken_region_ids(), vec!["1"]);
        // the mouse over the disc lights it
        let q = a.px(a.doc().region_inside("2"));
        a.script(&format!("move {} {}", q[0], q[1])).unwrap();
        assert_eq!(a.doc().region_hover().as_deref(), Some("2"));
        // a click takes the disc, another drops the ring: only the disc
        click_region(&mut a, "2");
        let mut t = a.doc().taken_region_ids();
        t.sort();
        assert_eq!(t, vec!["1", "2"]);
        click_region(&mut a, "1");
        assert_eq!(a.doc().taken_region_ids(), vec!["2"]);
        assert!(a.pull_set(10.0, crate::doc::Op::New));
        assert!(near(a.project.preview_doc().part.as_ref().unwrap().volume, 1000.0 * PI), "{}", a.note);
        a.pull_end(true);
        let last = a.project.recipe().last().unwrap().clone();
        assert!(last.starts_with("make height 10 regions at 50 "), "{last}");
        assert!(near(vol(&a), 1000.0 * PI));
        // a choice equal to the old rule writes no regions word; Esc forgets a choice
        let mut a = app("rect from 0 0 to 100 60; circle at 50 30 radius 10; key e");
        click_region(&mut a, "2");
        click_region(&mut a, "2");
        a.pull_set(10.0, crate::doc::Op::New);
        a.pull_end(true);
        assert_eq!(a.project.recipe().last().unwrap(), "make height 10");
        let mut a = app("rect from 0 0 to 100 60; circle at 50 30 radius 10; key e");
        click_region(&mut a, "2");
        a.pull_end(false);
        assert_eq!(a.doc().taken_region_ids(), vec!["1"]);
    }

    /// pictures for the docs: CADASTER_SHOTS=<folder> cargo test --release regions_pictures
    #[test]
    fn regions_pictures() {
        let Ok(dir) = std::env::var("CADASTER_SHOTS") else { return };
        // two circles crossing beside a plate with a hole: hover over the lens, take a crescent
        let mut a = app("rect from -40 -30 to 60 30; circle at 0 0 radius 15; circle at 15 0 radius 15; move 500 450; wheel 3; key e");
        a.pull_set(12.0, crate::doc::Op::New);
        let q = a.px([7.5, 0.0]);
        a.script(&format!("move {} {}", q[0], q[1])).unwrap();
        a.script(&format!("shot {dir}/regions-1-default-hover.ppm")).unwrap();
        // take the lens and the left crescent, drop the plate: then the height; the preview follows
        for p in [[7.5, 0.0], [-8.0, 0.0], [40.0, 20.0]] {
            let q = a.px(p);
            a.script(&format!("click {} {}", q[0], q[1])).unwrap();
        }
        a.pull_set(12.0, crate::doc::Op::New);
        let q = a.px([25.0, 5.0]);
        a.script(&format!("move {} {}", q[0], q[1])).unwrap();
        a.script(&format!("shot {dir}/regions-2-chosen.ppm")).unwrap();
        println!("{}", a.note);
        a.pull_end(true);
        a.script(&format!("shot {dir}/regions-3-made.ppm")).unwrap();
        println!("{:?}", a.project.recipe());
    }
}
