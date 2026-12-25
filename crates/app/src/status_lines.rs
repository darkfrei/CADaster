// the two lines over the view (0.0.91): a long one goes on in a next line instead of being cut off, and the size of the active part
use crate::app::App;
use crate::doc::short;

/// `text` in lines of at most `width` letters, broken at blanks where there are any; what does not fit in `most` lines ends in "..."
pub(crate) fn wrap(text: &str, width: usize, most: usize) -> Vec<String> {
    let width = width.max(8);
    let mut left: Vec<char> = text.chars().collect();
    let mut out = vec![];
    while !left.is_empty() && out.len() < most {
        if left.len() <= width {
            out.push(left.drain(..).collect());
            break;
        }
        let at = left[..=width].iter().rposition(|c| *c == ' ').filter(|&i| i > width / 2).unwrap_or(width);
        out.push(left.drain(..at).collect::<String>().trim_end().to_string());
        while left.first() == Some(&' ') {
            left.remove(0);
        }
    }
    if !left.is_empty() {
        if let Some(last) = out.last_mut() {
            *last = last.chars().take(width - 3).collect::<String>() + "...";
        }
    }
    out
}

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

#[cfg(test)]
mod tests {
    use super::wrap;

    #[test]
    fn a_long_line_goes_on_in_the_next() {
        assert_eq!(wrap("aaaa bbbb cccc", 9, 3), ["aaaa bbbb", "cccc"]);
        assert_eq!(wrap("aaaa bbbb cccc dddd eeee", 10, 2), ["aaaa bbbb", "cccc dd..."]);
        assert_eq!(wrap("abcdefghijklmnop", 8, 3), ["abcdefgh", "ijklmnop"]);
    }
}
