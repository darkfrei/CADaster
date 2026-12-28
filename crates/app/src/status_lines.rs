// the size of the active part, as the status line over the view says it
use crate::app::App;
use crate::doc::short;

impl App {
    /// the extent of the body of a row along x, y and z of the project, to 0.01 mm
    pub(crate) fn extent(&self, row: usize) -> Option<[f64; 3]> {
        let p = self.part_of(row).filter(|p| !p.points.is_empty())?;
        Some([0, 1, 2].map(|k| {
            let (lo, hi) = p.points.iter().fold((f64::MAX, f64::MIN), |m, q| (m.0.min(q[k]), m.1.max(q[k])));
            ((hi - lo) * 100.0).round() / 100.0
        }))
    }

    /// "size 40 x 30 x 10 mm"
    pub(crate) fn size_words(&self, row: usize) -> Option<String> {
        self.extent(row).map(|e| format!("size {} x {} x {} mm", short(e[0]), short(e[1]), short(e[2])))
    }
}
