// a symmetric matrix that is full only near its diagonal, kept row by row from the first
// place that is not zero. the rows are put in an order that keeps them short first

pub struct Sky {
    n: usize,
    first: Vec<usize>,
    // row i lies at start[i] .. start[i + 1], its last value is the diagonal
    start: Vec<usize>,
    val: Vec<f64>,
    pub dead: Vec<bool>,
}

/// an order of the rows where neighbours stay near (reverse cuthill-mckee)
pub fn order(near: &[Vec<u32>]) -> Vec<usize> {
    let n = near.len();
    let mut seen = vec![false; n];
    let mut out = Vec::with_capacity(n);
    for s in 0..n {
        if seen[s] {
            continue;
        }
        let s = far_end(near, far_end(near, s));
        seen[s] = true;
        let mut at = out.len();
        out.push(s);
        while at < out.len() {
            let mut next: Vec<usize> = near[out[at]].iter().map(|&x| x as usize).filter(|&x| !seen[x]).collect();
            next.sort_by_key(|&x| (near[x].len(), x));
            for x in next {
                if !seen[x] {
                    seen[x] = true;
                    out.push(x);
                }
            }
            at += 1;
        }
    }
    out.reverse();
    out
}

// a row far away from s
fn far_end(near: &[Vec<u32>], s: usize) -> usize {
    let mut seen = vec![false; near.len()];
    let mut line = vec![s];
    seen[s] = true;
    let mut at = 0;
    while at < line.len() {
        for &x in &near[line[at]] {
            if !seen[x as usize] {
                seen[x as usize] = true;
                line.push(x as usize);
            }
        }
        at += 1;
    }
    *line.last().unwrap_or(&s)
}

impl Sky {
    /// first[i]: the first place of row i that may be not zero
    pub fn new(first: Vec<usize>) -> Sky {
        let n = first.len();
        let mut start = Vec::with_capacity(n + 1);
        let mut at = 0;
        for (i, f) in first.iter().enumerate() {
            start.push(at);
            at += i + 1 - f;
        }
        start.push(at);
        Sky { n, first, start, val: vec![0.0; at], dead: vec![false; n] }
    }

    pub fn clear(&mut self) {
        self.val.iter_mut().for_each(|v| *v = 0.0);
        self.dead.iter_mut().for_each(|v| *v = false);
    }

    /// i >= j
    pub fn add(&mut self, i: usize, j: usize, v: f64) {
        self.val[self.start[i] + j - self.first[i]] += v;
    }

    /// splits the matrix into a triangle and its mirror. a row that the rows above already
    /// say (its rest is under eps) is marked dead and left out
    pub fn split(&mut self, eps: f64) {
        for i in 0..self.n {
            let fi = self.first[i];
            let (above, rest) = self.val.split_at_mut(self.start[i]);
            let row = &mut rest[..i + 1 - fi];
            for j in fi..i {
                if self.dead[j] {
                    row[j - fi] = 0.0;
                    continue;
                }
                let fj = self.first[j];
                let rj = &above[self.start[j]..self.start[j + 1]];
                let k = fi.max(fj);
                let s = dot(&row[k - fi..j - fi], &rj[k - fj..j - fj]);
                row[j - fi] = (row[j - fi] - s) / rj[j - fj];
            }
            let s = dot(&row[..i - fi], &row[..i - fi]);
            let p = row[i - fi] - s;
            if p < eps {
                self.dead[i] = true;
                row[i - fi] = 1.0;
            } else {
                row[i - fi] = p.sqrt();
            }
        }
    }

    /// solves in place; dead rows get 0
    pub fn solve(&self, b: &mut [f64]) {
        for i in 0..self.n {
            if self.dead[i] {
                b[i] = 0.0;
                continue;
            }
            let row = &self.val[self.start[i]..self.start[i + 1]];
            let f = self.first[i];
            b[i] = (b[i] - dot(&row[..i - f], &b[f..i])) / row[i - f];
        }
        for i in (0..self.n).rev() {
            if self.dead[i] {
                continue;
            }
            let row = &self.val[self.start[i]..self.start[i + 1]];
            let f = self.first[i];
            let x = b[i] / row[i - f];
            b[i] = x;
            for (k, v) in row[..i - f].iter().enumerate() {
                b[f + k] -= v * x;
            }
        }
    }
}

// four sums at once: the compiler turns this into wide instructions
fn dot(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len().min(b.len());
    let (a, b) = (&a[..n], &b[..n]);
    let mut s = [0.0; 4];
    let mut ca = a.chunks_exact(4);
    let mut cb = b.chunks_exact(4);
    for (x, y) in ca.by_ref().zip(cb.by_ref()) {
        for k in 0..4 {
            s[k] += x[k] * y[k];
        }
    }
    let rest: f64 = ca.remainder().iter().zip(cb.remainder()).map(|(x, y)| x * y).sum();
    s[0] + s[1] + s[2] + s[3] + rest
}
