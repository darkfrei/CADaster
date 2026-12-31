// MESHES IN THE WINDOW (underlay.rs is the project side): opening an STL file from the list or the file window, what the view shows of a
// mesh, the outline its section by the plane of the open sketch draws as a guide.
use crate::app::{App, Mode};
use crate::mesh_outline::Fit;
use crate::view::{blend, shade, Canvas};
use std::path::Path;

/// the line of the menu of a mesh
pub(crate) const SECTION: &str = "Section into the open sketch";

impl App {
    /// the settings of mesh.section
    pub(crate) fn mesh_fit(&self) -> (Fit, f64) {
        let fit = match self.set.s("mesh.fit") {
            "lines" => Fit::Lines,
            "spline" => Fit::Spline,
            _ => Fit::Arcs,
        };
        (fit, Some(self.set.n("mesh.within_mm")).filter(|v| *v > 0.0).unwrap_or(0.02))
    }

    /// the settings text.stroke and text.spacing
    pub(crate) fn text_sizes(&self) -> (f64, f64) {
        (Some(self.set.n("text.stroke")).filter(|v| *v > 0.0 && *v <= 0.5).unwrap_or(0.125), Some(self.set.n("text.spacing")).filter(|v| (-0.2..=2.0).contains(v)).unwrap_or(0.15))
    }

    /// File > Mesh for reference, where there is no file window: the STL files of the folder import-stl
    pub(crate) fn mesh_list(&mut self) {
        let items: Vec<String> = self.files_in("import-stl", &[".stl", ".STL"]).iter().map(|f| crate::stepin::ascii(f)).collect();
        match items.is_empty() {
            true => self.note = String::from("! no STL files in the folder import-stl beside the program: put them there, or drag a file onto the window"),
            false => self.popup_open("stl_open", items),
        }
    }

    pub(crate) fn mesh_chosen(&mut self, item: &str) {
        match self.files_in("import-stl", &[".stl", ".STL"]).into_iter().find(|f| crate::stepin::ascii(f) == item) {
            Some(f) => self.mesh_path(&crate::places::stl_files(&self.folder()).join(f)),
            None => self.note = format!("! {item} is not in the folder import-stl any more"),
        }
    }

    pub(crate) fn mesh_path(&mut self, path: &Path) {
        self.run(&format!("stl.open file \"{}\"", path.display()));
    }

    // the middle and the reach of the meshes that are shown
    pub(crate) fn mesh_reach(&self) -> Option<([f64; 3], f64)> {
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for i in (0..self.project.nodes.len()).filter(|i| self.project.visible(*i)) {
            let Some(p) = self.project.mesh_shown(i) else { continue };
            for q in &p.points {
                (0..3).for_each(|k| (lo[k], hi[k]) = (lo[k].min(q[k]), hi[k].max(q[k])));
            }
        }
        let half = [0, 1, 2].map(|k| (hi[k] - lo[k]) / 2.0);
        (lo[0] <= hi[0]).then(|| ([0, 1, 2].map(|k| lo[k] + half[k]), half.iter().map(|h| h * h).sum::<f64>().sqrt()))
    }

    /// a mesh was opened: with no body beside it the view shows it whole
    pub(crate) fn mesh_opened(&mut self, row: usize) {
        if self.part_doc().part.is_none() && self.mesh_reach().is_some() {
            self.fit();
        }
        self.show_in_tree(row);
    }

    pub(crate) fn meshes_paint(&self, c: &mut Canvas) {
        let sketch = self.mode == Mode::Sketch;
        for i in 0..self.project.nodes.len() {
            let Some(p) = self.project.mesh_shown(i).filter(|_| self.project.visible(i)) else { continue };
            let mut color = self.col("mesh_reference");
            if self.is_chosen(i) {
                color = blend(color, self.col("selected"), 0.35);
            }
            let bright = if sketch { self.set.n("view.sketch_body_brightness") } else { 1.0 };
            let color = shade(color, bright);
            // in the colours of its surfaces (surfaces_view.rs)
            let (own, marked) = self.surfaces_painted(i, p, bright).unwrap_or_else(|| (p.clone(), vec![]));
            let p = &own;
            let edge = self.col("text_dim");
            if self.section {
                let (o, towards) = self.section_plane();
                c.part(&p.cut_open(o, towards).shell, &self.view, color, edge, &marked, None, false);
            } else {
                c.part(p, &self.view, color, edge, &marked, None, false);
            }
            // in a sketch: where its plane cuts the mesh
            if sketch && (!self.project.sketch_open() || self.project.visible(self.project.open)) {
                let (w, h) = self.size;
                let f = self.sketch_frame();
                for l in p.cut_by(f.o, f.n).1 {
                    c.line(self.view.at(&l[0], w, h), self.view.at(&l[1], w, h), self.col("section"), Some(self.set.n("model.edge_lift_pixels") * 2.0), false);
                }
            }
        }
    }

    /// the menu line of a mesh
    pub(crate) fn mesh_section(&mut self, row: usize) {
        self.run(&format!("mesh.section row {}", self.project.name_of(row)));
    }
}
