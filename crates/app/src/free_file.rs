//! A PROGRAM THAT RUNS DOES NOT KEEP ITS FILE. Windows locks the file of a running program: it cannot be written over or deleted, and a
//! model's client keeps `cadaster --mcp` running for hours, so a new version could not be put in place. But a file that runs can be
//! RENAMED. So the running file moves to work\running\cadaster-<version>-<process>.exe and an equal copy takes its name, which nobody
//! holds. It stays one process with the same input and output: the client that started it notices nothing.
//!
//!   the order     the copy is whole before the running file moves; when the copy cannot take the name, the file goes back
//!   the paths     "the folder of the program" is the place it was started from (`program`, asked for once, before the move)
//!   the old ones  are deleted at the next start; Windows refuses that for those that still run, they wait for a later one
//!   when          --mcp: before it answers; a window: beside it, once it stands. Setting app.free_file; only Windows locks files,
//!                 elsewhere it is done only when CADASTER_FREE_FILE is set (to try it)
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

static PROGRAM: OnceLock<PathBuf> = OnceLock::new();

/// the file this program was started from; what the system says later may be the place it was moved to
pub(crate) fn program() -> std::io::Result<PathBuf> {
    if let Some(p) = PROGRAM.get() {
        return Ok(p.clone());
    }
    let p = std::env::current_exe()?;
    Ok(PROGRAM.get_or_init(|| p).clone())
}

/// is it to be done at all
pub(crate) fn wanted(set: &crate::settings::Settings) -> bool {
    set.s("app.free_file") != "off" && (cfg!(windows) || std::env::var_os("CADASTER_FREE_FILE").is_some())
}

/// moves the file `exe` that runs out of the way and puts an equal one in its place. Where it runs from now
pub(crate) fn free(exe: &Path) -> Result<PathBuf, String> {
    let base = exe.parent().ok_or("the program has no folder")?;
    let dir = crate::places::work(base).join("running");
    std::fs::create_dir_all(&dir).map_err(|e| format!("work\\running: {e}"))?;
    tidy(&dir);
    let ext = exe.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let id = std::process::id();
    let (new, old) = (dir.join(format!("new-{id}{ext}")), dir.join(format!("cadaster-{}-{id}{ext}", env!("CARGO_PKG_VERSION"))));
    let gone = |e: String| {
        let _ = std::fs::remove_file(&new);
        Err(e)
    };
    if let Err(e) = copy(exe, &new) {
        return gone(format!("the copy was not made: {e}"));
    }
    if let Err(e) = std::fs::rename(exe, &old) {
        return gone(format!("the running file cannot be moved: {e}"));
    }
    if let Err(e) = std::fs::rename(&new, exe) {
        let back = std::fs::rename(&old, exe);
        return gone(format!("the copy did not take its place: {e}{}", back.map_or_else(|b| format!("; AND THE PROGRAM FILE LIES IN {} NOW: {b}", old.display()), |()| String::new())));
    }
    Ok(old)
}

// as large and as old as the first one: the age decides whether an update is newer (main.rs, take_update)
fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    let n = std::fs::copy(from, to)?;
    let was = std::fs::metadata(from)?;
    if n != was.len() {
        return Err(std::io::Error::other("it is not whole"));
    }
    std::fs::OpenOptions::new().write(true).open(to)?.set_modified(was.modified()?)
}

// the files of programs that are over
fn tidy(dir: &Path) {
    for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = f.file_name().to_string_lossy().into_owned();
        if name.starts_with("cadaster-") || name.starts_with("new-") {
            let _ = std::fs::remove_file(f.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_running_file_moves_and_an_equal_one_stands_in_its_place() {
        let d = std::env::temp_dir().join(format!("cadaster-free-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let exe = d.join("cadaster.exe");
        std::fs::write(&exe, "the program").unwrap();
        let age = std::time::SystemTime::now() - std::time::Duration::from_secs(5000);
        std::fs::OpenOptions::new().write(true).open(&exe).unwrap().set_modified(age).unwrap();
        // (a handle on the first file stands for the program that runs: it follows the file)
        let runs = std::fs::File::open(&exe).unwrap();
        let old = free(&exe).unwrap();
        assert!(old.starts_with(d.join("work/running")) && old.extension().is_some_and(|e| e == "exe"));
        assert_eq!([&exe, &old].map(|p| std::fs::read_to_string(p).unwrap()), ["the program", "the program"]);
        let time = |p: &Path| std::fs::metadata(p).unwrap().modified().unwrap();
        assert_eq!(time(&exe), time(&old));
        // a new version is written over it; what runs is what it was
        std::fs::write(&exe, "the next version").unwrap();
        assert_eq!(std::io::read_to_string(&runs).unwrap(), "the program");
        // the next start clears the old ones away, nothing else
        std::fs::write(d.join("work/running/mine.txt"), "x").unwrap();
        std::fs::write(d.join("work/running/cadaster-0.0.1-7.exe"), "x").unwrap();
        free(&exe).unwrap();
        let mut left: Vec<String> = std::fs::read_dir(d.join("work/running")).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        left.sort();
        assert_eq!(left.len(), 2, "{left:?}");
        assert!(left[1] == "mine.txt" && std::fs::read_to_string(&exe).unwrap() == "the next version");
        // no file there: nothing is made and nothing is lost
        assert!(free(&d.join("nothing.exe")).is_err() && !d.join("nothing.exe").exists() && !d.join("work/running").join(format!("new-{}.exe", std::process::id())).exists());
        let _ = std::fs::remove_dir_all(&d);
    }
}
