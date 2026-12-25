// cadaster_thumbs.dll: the Windows explorer shows the picture a .cdg file keeps. A COM class with the two interfaces the
// documentation of Windows asks of a thumbnail handler:
//   IInitializeWithStream  the shell hands over the file as a stream (so the handler may run in the isolated process)
//   IThumbnailProvider     the shell asks for a bitmap of at most cx pixels
// It is registered by the program (command files.thumbnails on, crates/app/src/thumbnails.rs) under HKEY_CURRENT_USER.
// It writes what it did into %USERPROFILE%\AppData\LocalLow\cadaster-thumbnails.log (numbers and words, no names of files).
//
// NEVER RUN: written and linked on Linux.
#![cfg_attr(not(windows), allow(dead_code))]

pub mod cdg;

#[cfg(windows)]
mod com {
    use super::cdg;
    use std::ffi::c_void;
    use std::io::Write;
    use std::ptr::null_mut;
    use std::sync::atomic::{fence, AtomicU32, Ordering};

    type Hresult = i32;
    const S_OK: Hresult = 0;
    const S_FALSE: Hresult = 1;
    const E_NOINTERFACE: Hresult = 0x8000_4002_u32 as i32;
    const E_POINTER: Hresult = 0x8000_4003_u32 as i32;
    const E_FAIL: Hresult = 0x8000_4005_u32 as i32;
    const E_UNEXPECTED: Hresult = 0x8000_FFFF_u32 as i32;
    const CLASS_E_NOAGGREGATION: Hresult = 0x8004_0110_u32 as i32;
    const CLASS_E_CLASSNOTAVAILABLE: Hresult = 0x8004_0111_u32 as i32;
    /// HRESULT_FROM_WIN32(ERROR_ALREADY_INITIALIZED)
    const ALREADY_INITIALIZED: Hresult = 0x8007_04DF_u32 as i32;

    #[repr(C)]
    #[derive(PartialEq, Clone, Copy)]
    pub struct Guid(u32, u16, u16, [u8; 8]);

    const C0: [u8; 8] = [0xC0, 0, 0, 0, 0, 0, 0, 0x46];
    const IID_UNKNOWN: Guid = Guid(0, 0, 0, C0);
    const IID_CLASS_FACTORY: Guid = Guid(1, 0, 0, C0);
    const IID_INITIALIZE_WITH_STREAM: Guid = Guid(0xb824b49d, 0x22ac, 0x4161, [0xac, 0x8a, 0x99, 0x16, 0xe8, 0xfa, 0x3f, 0x7f]);
    const IID_THUMBNAIL_PROVIDER: Guid = Guid(0xe357fccd, 0xa995, 0x4576, [0xb0, 0x1f, 0x23, 0x46, 0x30, 0x15, 0x4e, 0x96]);
    /// {2DF0CE0B-2220-4F22-9ED4-0028E7503D69}: the same number stands in crates/app/src/thumbnails.rs
    const CLSID: Guid = Guid(0x2df0ce0b, 0x2220, 0x4f22, [0x9e, 0xd4, 0x00, 0x28, 0xe7, 0x50, 0x3d, 0x69]);

    /// objects and locks that are alive: the module may go when there are none
    static ALIVE: AtomicU32 = AtomicU32::new(0);

    #[repr(C)]
    struct BitmapInfoHeader {
        size: u32,
        width: i32,
        height: i32,
        planes: u16,
        bit_count: u16,
        compression: u32,
        size_image: u32,
        x_per_meter: i32,
        y_per_meter: i32,
        used: u32,
        important: u32,
    }

    /// BITMAPINFO with its one colour entry
    #[repr(C)]
    struct BitmapInfo {
        header: BitmapInfoHeader,
        colors: [u32; 1],
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn CreateDIBSection(dc: *mut c_void, info: *const BitmapInfo, usage: u32, bits: *mut *mut c_void, section: *mut c_void, offset: u32) -> *mut c_void;
    }

    fn log(text: &str) {
        let Some(home) = std::env::var_os("USERPROFILE") else { return };
        let path = std::path::Path::new(&home).join("AppData").join("LocalLow").join("cadaster-thumbnails.log");
        // (a log that grew long begins again)
        let long = std::fs::metadata(&path).is_ok_and(|m| m.len() > 100_000);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(!long).write(true).truncate(long).open(path) {
            let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            let _ = writeln!(f, "{time} {text}");
        }
    }

    // ---------------------------------------------------------------- the stream of the shell

    #[repr(C)]
    struct StreamVtbl {
        query_interface: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> Hresult,
        add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
        release: unsafe extern "system" fn(*mut c_void) -> u32,
        read: unsafe extern "system" fn(*mut c_void, *mut c_void, u32, *mut u32) -> Hresult,
    }

    #[repr(C)]
    struct Stream {
        vtbl: *const StreamVtbl,
    }

    /// the beginning of the file up to the end of its picture
    unsafe fn read_start(stream: *mut Stream) -> Result<Vec<u8>, &'static str> {
        let mut all: Vec<u8> = vec![];
        loop {
            let want = cdg::needed(&all)?;
            if want <= all.len() {
                return Ok(all);
            }
            if want > cdg::MOST_READ {
                return Err("the picture is too far in");
            }
            let at = all.len();
            all.resize(want, 0);
            let mut got = 0u32;
            // SAFETY: the stream is alive (we hold a reference); the buffer has room for want - at bytes
            let hr = unsafe { ((*(*stream).vtbl).read)(stream.cast(), all[at..].as_mut_ptr().cast(), (want - at) as u32, &mut got) };
            if hr < 0 || got == 0 {
                return Err("the file ends too early");
            }
            all.truncate(at + (got as usize).min(want - at));
        }
    }

    // ---------------------------------------------------------------- the thumbnail object

    #[repr(C)]
    struct InitVtbl {
        query_interface: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> Hresult,
        add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
        release: unsafe extern "system" fn(*mut c_void) -> u32,
        initialize: unsafe extern "system" fn(*mut c_void, *mut c_void, u32) -> Hresult,
    }

    #[repr(C)]
    struct ThumbVtbl {
        query_interface: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> Hresult,
        add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
        release: unsafe extern "system" fn(*mut c_void) -> u32,
        get_thumbnail: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void, *mut i32) -> Hresult,
    }

    /// one object, two faces: a pointer to `init` or to `thumb` is a pointer to the interface
    #[repr(C)]
    struct Handler {
        init: *const InitVtbl,
        thumb: *const ThumbVtbl,
        count: AtomicU32,
        stream: *mut Stream,
    }

    static INIT_VTBL: InitVtbl = InitVtbl { query_interface: init_query, add_ref: init_add_ref, release: init_release, initialize };
    static THUMB_VTBL: ThumbVtbl = ThumbVtbl { query_interface: thumb_query, add_ref: thumb_add_ref, release: thumb_release, get_thumbnail };

    // from the pointer to the second face back to the object
    unsafe fn whole(this: *mut c_void) -> *mut Handler {
        // SAFETY: `this` points to the field `thumb` of a Handler
        unsafe { this.cast::<u8>().sub(std::mem::offset_of!(Handler, thumb)).cast() }
    }

    unsafe fn query(h: *mut Handler, iid: *const Guid, out: *mut *mut c_void) -> Hresult {
        if iid.is_null() || out.is_null() {
            return E_POINTER;
        }
        // SAFETY: the pointers are not null; `h` is alive while its interface is called
        unsafe {
            *out = match *iid {
                IID_UNKNOWN | IID_INITIALIZE_WITH_STREAM => std::ptr::addr_of_mut!((*h).init).cast(),
                IID_THUMBNAIL_PROVIDER => std::ptr::addr_of_mut!((*h).thumb).cast(),
                _ => {
                    *out = null_mut();
                    return E_NOINTERFACE;
                }
            };
            add_ref(h);
        }
        S_OK
    }

    unsafe fn add_ref(h: *mut Handler) -> u32 {
        // SAFETY: `h` is alive
        unsafe { (*h).count.fetch_add(1, Ordering::Relaxed) + 1 }
    }

    unsafe fn release(h: *mut Handler) -> u32 {
        // SAFETY: `h` is alive; the last reference frees it once
        unsafe {
            let left = (*h).count.fetch_sub(1, Ordering::Release) - 1;
            if left == 0 {
                fence(Ordering::Acquire);
                let object = Box::from_raw(h);
                if !object.stream.is_null() {
                    ((*(*object.stream).vtbl).release)(object.stream.cast());
                }
                ALIVE.fetch_sub(1, Ordering::SeqCst);
            }
            left
        }
    }

    unsafe extern "system" fn init_query(this: *mut c_void, iid: *const Guid, out: *mut *mut c_void) -> Hresult {
        unsafe { query(this.cast(), iid, out) }
    }
    unsafe extern "system" fn init_add_ref(this: *mut c_void) -> u32 {
        unsafe { add_ref(this.cast()) }
    }
    unsafe extern "system" fn init_release(this: *mut c_void) -> u32 {
        unsafe { release(this.cast()) }
    }
    unsafe extern "system" fn thumb_query(this: *mut c_void, iid: *const Guid, out: *mut *mut c_void) -> Hresult {
        unsafe { query(whole(this), iid, out) }
    }
    unsafe extern "system" fn thumb_add_ref(this: *mut c_void) -> u32 {
        unsafe { add_ref(whole(this)) }
    }
    unsafe extern "system" fn thumb_release(this: *mut c_void) -> u32 {
        unsafe { release(whole(this)) }
    }

    /// IInitializeWithStream::Initialize: the stream is kept, it is read when the picture is asked for
    unsafe extern "system" fn initialize(this: *mut c_void, stream: *mut c_void, _mode: u32) -> Hresult {
        if stream.is_null() {
            return E_POINTER;
        }
        let h: *mut Handler = this.cast();
        // SAFETY: `this` is the object; the stream is a live IStream of the shell
        unsafe {
            if !(*h).stream.is_null() {
                return ALREADY_INITIALIZED;
            }
            let stream: *mut Stream = stream.cast();
            ((*(*stream).vtbl).add_ref)(stream.cast());
            (*h).stream = stream;
        }
        S_OK
    }

    /// IThumbnailProvider::GetThumbnail: a 32 bit bitmap, at most cx pixels wide and high, without transparency
    unsafe extern "system" fn get_thumbnail(this: *mut c_void, cx: u32, bitmap: *mut *mut c_void, alpha: *mut i32) -> Hresult {
        if bitmap.is_null() || alpha.is_null() {
            return E_POINTER;
        }
        // SAFETY: the pointers are not null; `this` is the second face of our object
        unsafe {
            *bitmap = null_mut();
            let stream = (*whole(this)).stream;
            if stream.is_null() {
                return E_UNEXPECTED;
            }
            // a fault of ours must not end the process of the shell
            let made = std::panic::catch_unwind(|| read_start(stream).and_then(|b| cdg::picture(&b)).map(|p| cdg::shrunk(p, cx as usize)));
            let picture = match made {
                Ok(Ok(p)) => p,
                Ok(Err(why)) => {
                    log(&format!("asked for {cx}: {why}"));
                    return E_FAIL;
                }
                Err(_) => {
                    log(&format!("asked for {cx}: a fault in the module"));
                    return E_FAIL;
                }
            };
            let info = BitmapInfo {
                header: BitmapInfoHeader { size: std::mem::size_of::<BitmapInfoHeader>() as u32, width: picture.width as i32, height: -(picture.height as i32), planes: 1, bit_count: 32, compression: 0, size_image: 0, x_per_meter: 0, y_per_meter: 0, used: 0, important: 0 },
                colors: [0],
            };
            let mut bits: *mut c_void = null_mut();
            let dib = CreateDIBSection(null_mut(), &info, 0, &mut bits, null_mut(), 0);
            if dib.is_null() || bits.is_null() {
                log(&format!("asked for {cx}: Windows made no bitmap"));
                return E_FAIL;
            }
            // SAFETY: the section holds width * height * 4 bytes, as many as `bgra`
            std::ptr::copy_nonoverlapping(picture.bgra.as_ptr(), bits.cast::<u8>(), picture.bgra.len());
            *bitmap = dib;
            // WTSAT_RGB: no alpha channel
            *alpha = 1;
            log(&format!("asked for {cx}: gave {} x {}", picture.width, picture.height));
        }
        S_OK
    }

    // ---------------------------------------------------------------- the class factory (one, never freed)

    #[repr(C)]
    struct FactoryVtbl {
        query_interface: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> Hresult,
        add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
        release: unsafe extern "system" fn(*mut c_void) -> u32,
        create_instance: unsafe extern "system" fn(*mut c_void, *mut c_void, *const Guid, *mut *mut c_void) -> Hresult,
        lock_server: unsafe extern "system" fn(*mut c_void, i32) -> Hresult,
    }

    #[repr(C)]
    struct Factory {
        vtbl: &'static FactoryVtbl,
    }

    static FACTORY_VTBL: FactoryVtbl = FactoryVtbl { query_interface: factory_query, add_ref: factory_count, release: factory_count, create_instance, lock_server };
    static FACTORY: Factory = Factory { vtbl: &FACTORY_VTBL };

    unsafe extern "system" fn factory_query(this: *mut c_void, iid: *const Guid, out: *mut *mut c_void) -> Hresult {
        if iid.is_null() || out.is_null() {
            return E_POINTER;
        }
        // SAFETY: both are not null
        unsafe {
            if *iid != IID_UNKNOWN && *iid != IID_CLASS_FACTORY {
                *out = null_mut();
                return E_NOINTERFACE;
            }
            *out = this;
        }
        S_OK
    }

    unsafe extern "system" fn factory_count(_: *mut c_void) -> u32 {
        1
    }

    unsafe extern "system" fn create_instance(_: *mut c_void, outer: *mut c_void, iid: *const Guid, out: *mut *mut c_void) -> Hresult {
        if out.is_null() {
            return E_POINTER;
        }
        // SAFETY: `out` is not null
        unsafe { *out = null_mut() };
        if !outer.is_null() {
            return CLASS_E_NOAGGREGATION;
        }
        ALIVE.fetch_add(1, Ordering::SeqCst);
        let h = Box::into_raw(Box::new(Handler { init: &INIT_VTBL, thumb: &THUMB_VTBL, count: AtomicU32::new(1), stream: null_mut() }));
        // SAFETY: `h` is new; the reference of the box goes to the caller when it has the face it asked for
        unsafe {
            let hr = query(h, iid, out);
            release(h);
            hr
        }
    }

    unsafe extern "system" fn lock_server(_: *mut c_void, lock: i32) -> Hresult {
        if lock != 0 {
            ALIVE.fetch_add(1, Ordering::SeqCst);
        } else {
            ALIVE.fetch_sub(1, Ordering::SeqCst);
        }
        S_OK
    }

    // ---------------------------------------------------------------- what the module exports

    #[no_mangle]
    pub unsafe extern "system" fn DllGetClassObject(class: *const Guid, iid: *const Guid, out: *mut *mut c_void) -> Hresult {
        if class.is_null() || iid.is_null() || out.is_null() {
            return E_POINTER;
        }
        // SAFETY: none is null
        unsafe {
            *out = null_mut();
            if *class != CLSID {
                return CLASS_E_CLASSNOTAVAILABLE;
            }
            log("loaded: the class is asked for");
            factory_query(std::ptr::addr_of!(FACTORY) as *mut c_void, iid, out)
        }
    }

    #[no_mangle]
    pub extern "system" fn DllCanUnloadNow() -> Hresult {
        if ALIVE.load(Ordering::SeqCst) == 0 { S_OK } else { S_FALSE }
    }
}
