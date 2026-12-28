//! The clipboard of the system, as text. Windows: the calls of user32 and kernel32 (no crate). Linux and macOS: the small
//! programs that reach it, when one of them is installed (wl-paste / wl-copy, xclip, xsel, pbpaste / pbcopy).
//! Tests have a clipboard of their own (`fake`), so that they touch nobody's.

#[cfg(test)]
thread_local!(static FAKE: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) });

#[cfg(test)]
pub(crate) fn get() -> Result<String, String> {
    Ok(FAKE.with(|f| f.borrow().clone()))
}

#[cfg(test)]
pub(crate) fn set(text: &str) -> Result<(), String> {
    FAKE.with(|f| *f.borrow_mut() = text.to_string());
    Ok(())
}

#[cfg(all(not(test), windows))]
pub(crate) fn get() -> Result<String, String> {
    win::get()
}

#[cfg(all(not(test), windows))]
pub(crate) fn set(text: &str) -> Result<(), String> {
    win::set(text)
}

#[cfg(all(not(test), not(windows)))]
pub(crate) fn get() -> Result<String, String> {
    for c in [&["wl-paste", "-n"][..], &["xclip", "-selection", "clipboard", "-o"], &["xsel", "-b", "-o"], &["pbpaste"]] {
        let run = std::process::Command::new(c[0]).args(&c[1..]).stderr(std::process::Stdio::null()).output();
        if let Ok(o) = run {
            if o.status.success() {
                return Ok(String::from_utf8_lossy(&o.stdout).into_owned());
            }
        }
    }
    Err(String::from("the clipboard is empty or cannot be reached: here it needs wl-paste, xclip or xsel"))
}

#[cfg(all(not(test), not(windows)))]
pub(crate) fn set(text: &str) -> Result<(), String> {
    use std::io::Write;
    use std::process::Stdio;
    for c in [&["wl-copy"][..], &["xclip", "-selection", "clipboard", "-i"], &["xsel", "-b", "-i"], &["pbcopy"]] {
        let Ok(mut child) = std::process::Command::new(c[0]).args(&c[1..]).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() else { continue };
        let written = child.stdin.take().is_some_and(|mut i| i.write_all(text.as_bytes()).is_ok());
        if child.wait().is_ok_and(|s| s.success()) && written {
            return Ok(());
        }
    }
    Err(String::from("nothing was copied: here the clipboard needs wl-copy, xclip or xsel"))
}

#[cfg(all(not(test), windows))]
mod win {
    use std::ffi::c_void;
    type Handle = *mut c_void;
    const UNICODE_TEXT: u32 = 13;
    const MOVEABLE: u32 = 2;

    #[link(name = "user32")]
    extern "system" {
        fn OpenClipboard(owner: Handle) -> i32;
        fn CloseClipboard() -> i32;
        fn EmptyClipboard() -> i32;
        fn GetClipboardData(format: u32) -> Handle;
        fn SetClipboardData(format: u32, data: Handle) -> Handle;
        fn GetActiveWindow() -> Handle;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalAlloc(flags: u32, bytes: usize) -> Handle;
        fn GlobalFree(mem: Handle) -> Handle;
        fn GlobalLock(mem: Handle) -> *mut c_void;
        fn GlobalUnlock(mem: Handle) -> i32;
        fn GlobalSize(mem: Handle) -> usize;
    }

    /// the clipboard is open while this lives (another program may hold it for a moment: a few tries)
    struct Open;

    impl Open {
        fn new() -> Result<Open, String> {
            for _ in 0..10 {
                // SAFETY: the window of this thread or none
                if unsafe { OpenClipboard(GetActiveWindow()) } != 0 {
                    return Ok(Open);
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            Err(String::from("the clipboard is held by another program"))
        }
    }

    impl Drop for Open {
        fn drop(&mut self) {
            // SAFETY: it was opened
            unsafe { CloseClipboard() };
        }
    }

    pub(super) fn get() -> Result<String, String> {
        let _open = Open::new()?;
        // SAFETY: the handle belongs to the clipboard, which is open; it is read no farther than its size says
        unsafe {
            let h = GetClipboardData(UNICODE_TEXT);
            if h.is_null() {
                return Err(String::from("the clipboard holds no text"));
            }
            let p = GlobalLock(h) as *const u16;
            if p.is_null() {
                return Err(String::from("the clipboard cannot be read"));
            }
            let most = GlobalSize(h) / 2;
            let n = (0..most).find(|&i| *p.add(i) == 0).unwrap_or(most);
            let text = String::from_utf16_lossy(std::slice::from_raw_parts(p, n));
            GlobalUnlock(h);
            Ok(text)
        }
    }

    pub(super) fn set(text: &str) -> Result<(), String> {
        let wide: Vec<u16> = text.replace("\r\n", "\n").replace('\n', "\r\n").encode_utf16().chain([0]).collect();
        let _open = Open::new()?;
        // SAFETY: the memory is as long as what is copied into it; once it is given to the clipboard it is not touched again
        unsafe {
            if EmptyClipboard() == 0 {
                return Err(String::from("the clipboard cannot be emptied"));
            }
            let h = GlobalAlloc(MOVEABLE, wide.len() * 2);
            if h.is_null() {
                return Err(String::from("no memory for the clipboard"));
            }
            let p = GlobalLock(h) as *mut u16;
            if p.is_null() {
                GlobalFree(h);
                return Err(String::from("no memory for the clipboard"));
            }
            std::ptr::copy_nonoverlapping(wide.as_ptr(), p, wide.len());
            GlobalUnlock(h);
            if SetClipboardData(UNICODE_TEXT, h).is_null() {
                GlobalFree(h);
                return Err(String::from("the clipboard did not take the text"));
            }
            Ok(())
        }
    }
}
