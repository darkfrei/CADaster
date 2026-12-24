// ONE WINDOW (setting app.one_window): a start of the program with a file (a double click on a .cdf, .cdg or .step, a file dropped on the
// program file) hands the file to a window that is open and ends. Without a file every start is a window of its own.
//
// How they find each other: a window listens on 127.0.0.1, on a port the system gives it, and writes a small file work\windows\<port>.txt
// with a secret word in it (the folder belongs to the program of this person). A start with a file reads these files, the one used last
// first, and tells the window the word and the path. An answer that begins with the same word says that the window has it; no answer
// means that window is gone, and its file goes too. The window writes its file again whenever it comes to the front.
//
// Two starts at one moment (two files marked and opened together): the one that comes first makes the file `starting`; the other waits
// until it listens. So one window opens and takes both.
//
// The part for Windows (`front`) lets the open window come to the front: Windows allows that only to the program the person just started,
// which can hand the right on. It was never run so far, only written for x86_64-pc-windows-gnu.
use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const HELLO: &str = "cadaster-open";
/// a window answers at once, its listener is a thread of its own
const WAIT: Duration = Duration::from_millis(1500);
/// a window on this machine takes a connection at once, also while it is busy: the system does it for its listener. Windows
/// lets a connection to a port that nobody has run into the timeout: each file of a window that was ended by force costs this
const CONNECT: Duration = Duration::from_millis(300);
/// longer than this a start does not hold up another one
const START: Duration = Duration::from_secs(4);

type Wake = Box<dyn Fn() + Send>;

/// what a window that listens has
#[derive(Default)]
pub(crate) struct Post {
    files: Mutex<Vec<PathBuf>>,
    wake: Mutex<Option<Wake>>,
}

impl Post {
    /// the files that came in since the last call
    pub fn take(&self) -> Vec<PathBuf> {
        self.files.lock().map(|mut f| std::mem::take(&mut *f)).unwrap_or_default()
    }

    /// from now on the window is woken when a file comes (what came before is there already)
    pub fn wakes(&self, how: impl Fn() + Send + 'static) {
        if let Ok(mut w) = self.wake.lock() {
            *w = Some(Box::new(how));
        }
    }
}

/// the place where a window can be found; it is taken away when the window closes
pub(crate) struct Door {
    pub post: Arc<Post>,
    file: PathBuf,
    text: String,
}

impl Door {
    /// this window was used last: the next file comes here
    pub fn used(&self) {
        let _ = std::fs::write(&self.file, &self.text);
    }
}

impl Drop for Door {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.file);
    }
}

fn folder(base: &Path) -> PathBuf {
    crate::places::work(base).join("windows")
}

// a word nobody guesses: the random keys of the standard library (new ones for every map), and the time
fn secret() -> String {
    use std::hash::{BuildHasher, Hasher};
    (0..2u8).map(|i| {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u8(i);
        h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos()));
        h.write_u32(std::process::id());
        format!("{:016x}", h.finish())
    }).collect()
}

/// this start holds up others until it is dropped
struct Starting(Option<PathBuf>);

impl Starting {
    fn new(base: &Path) -> Starting {
        let dir = folder(base);
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join("starting");
        let since = std::time::Instant::now();
        loop {
            match std::fs::OpenOptions::new().write(true).create_new(true).open(&file) {
                Ok(_) => return Starting(Some(file)),
                // left over from a start that was broken off, or the folder cannot be written: go on without
                Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists && e.kind() != std::io::ErrorKind::PermissionDenied => return Starting(None),
                Err(_) => {
                    let old = std::fs::metadata(&file).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|t| t > START);
                    if old || since.elapsed() > START {
                        let _ = std::fs::remove_file(&file);
                        if since.elapsed() > START + Duration::from_secs(1) {
                            return Starting(None);
                        }
                    }
                    std::thread::sleep(Duration::from_millis(15));
                }
            }
        }
    }
}

impl Drop for Starting {
    fn drop(&mut self) {
        if let Some(f) = self.0.take() {
            let _ = std::fs::remove_file(f);
        }
    }
}

/// what a start of the program does
pub(crate) enum Start {
    /// a window that is open has the file
    Handed,
    /// this start is a window; None: it cannot be found by others (no port, no folder)
    Window(Option<Door>),
}

/// at a start: gives the file to a window that is open, else this one is a window that listens from now on
pub(crate) fn start(base: &Path, file: Option<&Path>) -> Start {
    let _alone = Starting::new(base);
    if let Some(f) = file {
        // (the other window has another folder of its own)
        let whole = std::path::absolute(f).unwrap_or_else(|_| f.to_path_buf());
        if hand_over(base, &whole) {
            return Start::Handed;
        }
    }
    Start::Window(listen(base))
}

fn hand_over(base: &Path, file: &Path) -> bool {
    // a path that is no text, or holds a line end, cannot be told
    let Some(path) = file.to_str().filter(|p| !p.contains(['\n', '\r'])) else { return false };
    let mut all: Vec<(std::time::SystemTime, u16, PathBuf)> = std::fs::read_dir(folder(base)).into_iter().flatten().flatten().filter_map(|e| {
        let port = e.file_name().to_str()?.strip_suffix(".txt")?.parse().ok()?;
        Some((e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), port, e.path()))
    }).collect();
    all.sort_by(|a, b| b.cmp(a));
    all.into_iter().any(|(_, port, at)| {
        let text = std::fs::read_to_string(&at).unwrap_or_default();
        let mut words = text.split_whitespace();
        let (Some(word), pid) = (words.next(), words.next().and_then(|p| p.parse::<u32>().ok())) else { return false };
        let done = tell_soon(port, word, path, pid);
        if done.is_none() {
            crate::start_log::mark(crate::start_log::Kind::OneWindow, "a window that is gone", "nobody listens, its file is removed");
            // nobody is there any more
            let _ = std::fs::remove_file(&at);
        }
        done == Some(true)
    })
}

// as `tell`, but the connection is waited for only CONNECT long
fn tell_soon(port: u16, word: &str, path: &str, pid: Option<u32>) -> Option<bool> {
    let mut s = TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], port)), CONNECT).ok()?;
    let _ = (s.set_read_timeout(Some(WAIT)), s.set_write_timeout(Some(WAIT)));
    // before the window is told: it may come to the front at once
    if let Some(pid) = pid {
        front::allow(pid);
    }
    let mut ask = || {
        s.write_all(format!("{HELLO} {word} {path}\n").as_bytes()).ok()?;
        let mut line = String::new();
        BufReader::new(&s).read_line(&mut line).ok()?;
        (line.trim() == format!("{word} taken")).then_some(())
    };
    Some(ask().is_some())
}

fn listen(base: &Path) -> Option<Door> {
    let server = TcpListener::bind(("127.0.0.1", 0)).ok()?;
    let port = server.local_addr().ok()?.port();
    let word = secret();
    let post = Arc::new(Post::default());
    let door = Door { post: post.clone(), file: folder(base).join(format!("{port}.txt")), text: format!("{word} {}\n", std::process::id()) };
    std::fs::write(&door.file, &door.text).ok()?;
    std::thread::spawn(move || {
        for s in server.incoming().flatten() {
            let _ = answer(&s, &word, &post);
        }
    });
    Some(door)
}

// one start that hands a file over. Whoever does not know the word gets nothing
fn answer(mut s: &TcpStream, word: &str, post: &Post) -> Option<()> {
    s.set_read_timeout(Some(WAIT)).ok()?;
    let mut line = String::new();
    // (no path is longer than this)
    BufReader::new(std::io::Read::take(s, 70_000)).read_line(&mut line).ok()?;
    let path = line.trim_end_matches(['\n', '\r']).strip_prefix(HELLO)?.strip_prefix(' ')?.strip_prefix(word)?.strip_prefix(' ')?;
    post.files.lock().ok()?.push(PathBuf::from(path));
    s.write_all(format!("{word} taken\n").as_bytes()).ok()?;
    if let Some(w) = post.wake.lock().ok()?.as_ref() {
        w();
    }
    Some(())
}

/// the window of another process may come to the front
#[cfg(windows)]
mod front {
    #[link(name = "user32")]
    extern "system" {
        fn AllowSetForegroundWindow(process: u32) -> i32;
    }

    pub fn allow(pid: u32) {
        // SAFETY: a plain call of winuser.h with a number; a wrong one is refused
        unsafe {
            AllowSetForegroundWindow(pid);
        }
    }
}

#[cfg(not(windows))]
mod front {
    pub fn allow(_: u32) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("cadaster-window-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn window(s: Start) -> Door {
        match s {
            Start::Window(Some(d)) => d,
            Start::Window(None) => panic!("it does not listen"),
            Start::Handed => panic!("handed over"),
        }
    }

    #[test]
    fn a_file_goes_to_the_window_that_was_used_last() {
        let d = dir("last");
        let first = window(start(&d, Some(Path::new("/x/one.cdf"))));
        // without a file: a second window
        let second = window(start(&d, None));
        std::thread::sleep(Duration::from_millis(20));
        first.used();
        let woken = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let w = woken.clone();
        first.post.wakes(move || { w.fetch_add(1, std::sync::atomic::Ordering::SeqCst); });
        assert!(matches!(start(&d, Some(Path::new("/x/Größe 2.cdg"))), Start::Handed));
        assert_eq!(first.post.take(), [PathBuf::from("/x/Größe 2.cdg")]);
        std::thread::sleep(Duration::from_millis(50));
        assert!(second.post.take().is_empty() && woken.load(std::sync::atomic::Ordering::SeqCst) == 1);
        // a path that is not whole is made whole: the window stands in another folder
        assert!(matches!(start(&d, Some(Path::new("three.cdf"))), Start::Handed));
        assert!(first.post.take()[0].is_absolute());
        // the last one is closed: the other takes it
        drop(first);
        assert!(matches!(start(&d, Some(Path::new("/x/four.cdf"))), Start::Handed));
        assert_eq!(second.post.take().len(), 1);
        drop(second);
        window(start(&d, Some(Path::new("/x/five.cdf"))));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn what_was_left_behind_stops_nothing() {
        let d = dir("left");
        std::fs::create_dir_all(folder(&d)).unwrap();
        // a window that broke down: its port is free
        let free = TcpListener::bind(("127.0.0.1", 0)).unwrap().local_addr().unwrap().port();
        let gone = folder(&d).join(format!("{free}.txt"));
        std::fs::write(&gone, "abc 1\n").unwrap();
        // another program has the port: it hears a line it does not know and says something else
        let other = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        std::fs::write(folder(&d).join(format!("{}.txt", other.local_addr().unwrap().port())), "abc 1\n").unwrap();
        std::thread::spawn(move || {
            let (mut s, _) = other.accept().unwrap();
            let _ = s.write_all(b"HTTP/1.1 400\n");
        });
        let w = window(start(&d, Some(Path::new("/x/one.cdf"))));
        assert!(!gone.exists() && w.file.exists());
        // a wrong word is not listened to
        let port: u16 = w.file.file_stem().unwrap().to_str().unwrap().parse().unwrap();
        assert_eq!(tell_soon(port, "wrong", "/x/evil.cdf", None), Some(false));
        assert!(w.post.take().is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn files_opened_at_one_moment_come_into_one_window() {
        let d = dir("moment");
        let all: Vec<Start> = std::thread::scope(|s| (0..8).map(|i| { let d = &d; s.spawn(move || start(d, Some(&PathBuf::from(format!("/x/{i}.cdf"))))) }).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
        let doors: Vec<Door> = all.into_iter().filter_map(|s| if let Start::Window(d) = s { d } else { None }).collect();
        assert_eq!(doors.len(), 1);
        assert_eq!(doors[0].post.take().len(), 7);
        let _ = std::fs::remove_dir_all(&d);
    }
}
