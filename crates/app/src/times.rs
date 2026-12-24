// WHERE THE TIME OF A COMMAND GOES. With CADASTER_TIMES=1 every command of a project that is read writes one line to the standard
// error: its number, its first word, its seconds, and inside it the seconds and calls of the works that are named here with `of`.
// A work inside another one is counted in both. Without the variable nothing is measured.
use std::cell::RefCell;
use std::sync::OnceLock;
use std::time::Instant;

type Row = (&'static str, f64, usize);

thread_local! {
    static ROWS: RefCell<Vec<Row>> = const { RefCell::new(vec![]) };
}

pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("CADASTER_TIMES").is_some())
}

/// does the work and counts it under this name
pub(crate) fn of<T>(name: &'static str, work: impl FnOnce() -> T) -> T {
    if !on() {
        return work();
    }
    let t = Instant::now();
    let done = work();
    let secs = t.elapsed().as_secs_f64();
    ROWS.with_borrow_mut(|r| match r.iter_mut().find(|r| r.0 == name) {
        Some(r) => (r.1, r.2) = (r.1 + secs, r.2 + 1),
        None => r.push((name, secs, 1)),
    });
    done
}

/// a command is over: its line, and the counting begins anew
pub(crate) fn command(n: usize, line: &str, since: Instant) {
    if !on() {
        return;
    }
    let mut rows = ROWS.with_borrow_mut(std::mem::take);
    rows.sort_by(|a, b| b.1.total_cmp(&a.1));
    let inside: Vec<String> = rows.iter().filter(|r| r.1 >= 0.001).map(|r| format!("{} {:.3} ({}x)", r.0, r.1, r.2)).collect();
    eprintln!("{n:4} {:8.3} s  {:<16} {}", since.elapsed().as_secs_f64(), line.split_whitespace().next().unwrap_or(""), inside.join(", "));
}

/// the same for a work that began at `since`
pub(crate) fn add(name: &'static str, since: Instant) {
    if on() {
        let secs = since.elapsed().as_secs_f64();
        of(name, || ());
        ROWS.with_borrow_mut(|r| r.iter_mut().filter(|r| r.0 == name).for_each(|r| r.1 += secs));
    }
}
