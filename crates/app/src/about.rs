// what a saved file says about the program that wrote it (the head of a .cdf, of the formula in a .cdg and of the
// working project): comment lines after the line of the format, which every version skips:
//
//   # written by CADaster 0.0.81
//   # fork main
//   # days since first start 12        (or: unknown)
//   # saved 2026-12-24                 (UTC)
//
// Nothing in them names the person or the machine. The date of the first start of this installation is kept in
// settings/first-start.txt beside the program: written once, never changed.
use crate::app::App;
use std::path::Path;

/// the inner name of this line of the program: who forks it changes this one word
pub const FORK: &str = "main";

pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");

const BY: &str = "# written by CADaster ";
const FORK_WORD: &str = "# fork ";
const DAYS: &str = "# days since first start ";
const SAVED: &str = "# saved ";
const FIRST_FILE: &str = "first-start.txt";

/// what the program knows of the calendar; days are counted from 1970-01-01
#[derive(Clone, Copy, Default)]
pub(crate) struct Clock {
    /// the day of the first start of this installation; None: it is not known (a run without files, a damaged file)
    pub first: Option<i64>,
    /// a day a test sets; None: the day of the machine
    pub today: Option<i64>,
}

impl Clock {
    pub(crate) fn today(&self) -> Option<i64> {
        self.today.or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok().map(|d| (d.as_secs() / 86400) as i64))
    }

    /// whole days since the first start; None: unknown (also when the clock went back behind it)
    pub(crate) fn days(&self) -> Option<i64> {
        Some(self.today()? - self.first?).filter(|d| *d >= 0)
    }

    fn days_word(&self) -> String {
        self.days().map_or_else(|| String::from("unknown"), |d| d.to_string())
    }
}

// (year, month, day) of a day number and back (the proleptic Gregorian calendar)
pub(crate) fn date_of(day: i64) -> (i64, i64, i64) {
    let z = day + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, doy - (153 * mp + 2) / 5 + 1)
}

pub(crate) fn date_text(day: i64) -> String {
    let (y, m, d) = date_of(day);
    format!("{y:04}-{m:02}-{d:02}")
}

pub(crate) fn day_of(text: &str) -> Option<i64> {
    let mut w = text.trim().split('-').map(|p| p.parse::<i64>().ok());
    let (y, m, d) = (w.next()??, w.next()??, w.next()??);
    if w.next().is_some() || !(1970..=9999).contains(&y) || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let yy = y - i64::from(m <= 2);
    let era = yy.div_euclid(400);
    let yoe = yy - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let day = era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468;
    (date_of(day) == (y, m, d)).then_some(day)
}

/// the day of the first start of the installation in this folder. When settings/first-start.txt is not there it is
/// written with `today`; it is never written again. None: it cannot be read or written
pub(crate) fn first_start(base: &Path, today: Option<i64>) -> Option<i64> {
    let path = crate::places::settings(base).join(FIRST_FILE);
    match std::fs::read_to_string(&path) {
        Ok(t) => day_of(&t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let today = today?;
            let _ = std::fs::create_dir_all(crate::places::settings(base));
            crate::keeping::write(&path, format!("{}\n", date_text(today))).ok().map(|()| today)
        }
        Err(_) => None,
    }
}

/// the lines that follow the line of the format, each with its end
pub(crate) fn head(clock: &Clock) -> String {
    let saved = clock.today().map_or_else(|| String::from("unknown"), date_text);
    format!("{BY}{VERSION}\n{FORK_WORD}{FORK}\n{DAYS}{}\n{SAVED}{saved}\n", clock.days_word())
}

// the version and the fork the head of a project text says
fn written_by(text: &str) -> (Option<&str>, Option<&str>) {
    let (mut version, mut fork) = (None, None);
    for line in text.trim_start_matches('\u{feff}').lines().take_while(|l| l.starts_with('#')).take(12) {
        version = version.or_else(|| line.strip_prefix(BY).map(str::trim));
        fork = fork.or_else(|| line.strip_prefix(FORK_WORD).map(str::trim));
    }
    (version, fork)
}

pub(crate) fn parts(v: &str) -> Vec<u64> {
    v.split('.').map(|p| p.parse().unwrap_or(0)).collect()
}

/// a plain word for a file of another fork or of a newer version; None: nothing to say
pub(crate) fn maker_note(text: &str) -> Option<String> {
    let text = &crate::verbs_files::old_notes(text);
    let (version, fork) = written_by(text);
    let other = fork.is_some_and(|f| f != FORK);
    let newer = version.is_some_and(|v| parts(v) > parts(VERSION));
    // (the names come from a file: letters the program can draw, and not too many of them)
    let plain = |s: &str| crate::stepin::ascii(&s.chars().take(40).collect::<String>());
    (other || newer).then(|| format!("written by fork {}, version {}", plain(fork.unwrap_or("unknown")), plain(version.unwrap_or("unknown"))))
}

/// `maker_note` of the bytes of a project file of either kind
pub(crate) fn maker_note_of(bytes: &[u8]) -> Option<String> {
    match crate::fullfile::formula_of(bytes) {
        Some(f) => maker_note(f),
        None => maker_note(std::str::from_utf8(bytes).ok()?),
    }
}

impl App {
    /// the word `about`: the program, its fork, the days since its first start
    pub(crate) fn about_words(&self) -> String {
        format!("CADaster {VERSION}, fork {FORK}, days since the first start: {}", self.clock.days_word())
    }
}
