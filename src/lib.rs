//! XeFG XMX: a native mod for VODKA (and vodka-rdna). No file of VODKA or Intel is changed.
//!
//! VODKA loads the mods before it opens Intel's `libxess_fg.dll`. This one redirects the program's imports of
//! `LoadLibraryExW` and `GetProcAddress`: once the known XeFG build is loaded, and before its first context, it lifts
//! the 2x cap, paces the generated frames and (model = xmx) installs MFG-Unlocker's ported multi frame model. Four of
//! XeFG's exports are answered with functions of ours so the multiplier can be changed while the game runs. With any
//! other XeFG build it does nothing.
//!
//! Settings, logs and the model's shaders are in the `XeFG-XMX` folder it makes beside itself.
//! xeunlock.rs and xepacing.rs come from VGLALALA/vodka-rdna (GPL-3.0-or-later).

mod shaders;
mod xepacing;
mod xeunlock;

use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};

use windows_sys::Win32::Foundation::{FARPROC, HANDLE, HMODULE};
use windows_sys::Win32::System::LibraryLoader::{
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, GetModuleFileNameW,
    GetModuleHandleExW, GetModuleHandleW, GetProcAddress,
};
use windows_sys::Win32::System::Memory::{PAGE_READWRITE, VirtualProtect};
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

struct Settings { multiplier: u32, xmx: bool, vram_saver: bool, download: bool }

fn parse(text: &str) -> Settings {
    let mut s = Settings { multiplier: 3, xmx: true, vram_saver: true, download: true };
    for line in text.lines() {
        let line = line.split([';', '#']).next().unwrap_or("");
        let Some((key, value)) = line.split_once('=') else { continue };
        let value = value.trim().to_ascii_lowercase();
        match key.trim().to_ascii_lowercase().as_str() {
            "multiplier" => if let Ok(n) = value.trim_end_matches('x').parse::<u32>() { s.multiplier = n.clamp(2, 6) },
            "model" => s.xmx = value != "intel",
            "vram_saver" => s.vram_saver = !matches!(value.as_str(), "off" | "0" | "no" | "false"),
            "download" => s.download = !matches!(value.as_str(), "off" | "0" | "no" | "false"),
            _ => {}
        }
    }
    s
}

struct Loaded { original: usize, most: u32 }

fn folder() -> PathBuf {
    let mut module: HMODULE = std::ptr::null_mut();
    let mut path = [0u16; 2048];
    // SAFETY: an address inside this DLL, and a buffer of the given length.
    let n = unsafe {
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            folder as *const () as *const u16, &mut module);
        GetModuleFileNameW(module, path.as_mut_ptr(), path.len() as u32)
    };
    PathBuf::from(String::from_utf16_lossy(&path[..n as usize])).parent().map(|p| p.join("XeFG-XMX")).unwrap_or_default()
}

const DEFAULTS: &str = "; XeFG XMX\r\n; [ES] Frames en pantalla por cada frame real: 2x, 3x, 4x, 5x o 6x. En el juego: RePag = mas, AvPag = menos.\r\n; [EN] Frames shown for each real one: 2x, 3x, 4x, 5x or 6x. In game: PageUp = more, PageDown = less.\r\nmultiplier = 3x\r\n; [ES] xmx = modelo multi-frame portado, intel = modelo normal de Intel (reinicia el juego)\r\n; [EN] xmx = ported multi frame model, intel = Intel's normal model (restart the game)\r\nmodel = xmx\r\n; [ES] on = ahorra VRAM (LARP_ALIAS_SHARE=1 de VODKA), off = no lo toca (reinicia el juego)\r\n; [EN] on = saves VRAM (VODKA's LARP_ALIAS_SHARE=1), off = leaves it alone (restart the game)\r\nvram_saver = on\r\n; [ES] on = la primera vez descarga los shaders del modelo XMX (GitHub de dashdogy, 5 MB) y los comprueba, off = no usa internet\r\n; [EN] on = the first time, downloads the XMX model's shaders (dashdogy's GitHub, 5 MB) and checks them, off = no internet\r\ndownload = on\r\n";

const ALIAS_SHARE: &str = "LARP_ALIAS_SHARE";
static SAVER: OnceLock<&str> = OnceLock::new();

/// VODKA lets the textures of the game's alias pool share memory by itself only on cards under 10 GB. Asked for here,
/// before it reads the switch; a value the user set stays.
fn save_vram() {
    let wanted = parse(&std::fs::read_to_string(folder().join("xemfg.ini")).unwrap_or_default()).vram_saver;
    let _ = SAVER.set(if std::env::var_os(ALIAS_SHARE).is_some_and(|v| !v.is_empty()) {
        "LARP_ALIAS_SHARE was already set and stays as it is"
    } else if wanted {
        // SAFETY: the mods load before the program starts any thread that reads the environment.
        unsafe { std::env::set_var(ALIAS_SHARE, "1") };
        "LARP_ALIAS_SHARE=1 set by this mod"
    } else {
        "off in xemfg.ini"
    });
}

static LOADED: OnceLock<Loaded> = OnceLock::new();

/// What was done to XeFG; an untouched one until [`setup`] ran.
fn loaded() -> &'static Loaded {
    LOADED.get().unwrap_or(&Loaded { original: 0, most: 2 })
}

/// Right after the program loaded `libxess_fg.dll`, on its thread and outside the loader's lock.
fn setup(original: HMODULE) {
    LOADED.get_or_init(|| {
        let dir = folder();
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(file) = std::fs::File::create(dir.join("xefg-xmx.log")) {
            let _ = tracing_subscriber::fmt().with_ansi(false).with_target(false)
                .with_writer(std::sync::Mutex::new(file)).try_init();
        }
        let ini = dir.join("xemfg.ini");
        if !ini.exists() { let _ = std::fs::write(&ini, DEFAULTS); }
        let set = parse(&std::fs::read_to_string(&ini).unwrap_or_default());
        tracing::info!(version = env!("CARGO_PKG_VERSION"), multiplier = set.multiplier, model = if set.xmx { "xmx" } else { "intel" }, "XeFG XMX mod");
        tracing::info!(what = SAVER.get().copied().unwrap_or("not run"), "VRAM saver");
        // Before anything is written: another build, or a file put in its place, is left as it is.
        if let Err(why) = xeunlock::check_build(original.cast::<u8>() as *const u8) {
            tracing::warn!(why, "this XeFG is not the known one: nothing was changed");
            return Loaded { original: 0, most: 2 };
        }
        // The port first: without it XeFG must keep its 2x model for every count, as vodka-rdna does.
        let ported = set.xmx && have_shaders(&dir, set.download) && install_port(original);
        if set.xmx && !ported {
            tracing::warn!("the XMX model was not installed; Intel's 2x model is used");
        }
        // Room for every count, so it can be changed while the game runs.
        let most = match xeunlock::apply(original, MOST - 1, !ported) {
            Ok(_) => { xepacing::install(original); WANTED.store(set.multiplier, Relaxed); MOST }
            Err(why) => { tracing::warn!(why, "not unlocked, stays at 2x"); 2 }
        };
        tracing::info!(start = WANTED.load(Relaxed), most, model = if ported { "xmx (16)" } else { "intel (18)" }, "ready");
        Loaded { original: original as usize, most }
    });
}

type LoadLibraryExWFn = unsafe extern "system" fn(*const u16, HANDLE, u32) -> HMODULE;
type GetProcAddressFn = unsafe extern "system" fn(HMODULE, *const u8) -> FARPROC;
static REAL_LOAD: AtomicUsize = AtomicUsize::new(0);
static REAL_PROC: AtomicUsize = AtomicUsize::new(0);

fn is_xefg(path: &[u16]) -> bool {
    let path = String::from_utf16_lossy(path);
    path.rsplit(['\\', '/']).next().is_some_and(|name| name.eq_ignore_ascii_case("libxess_fg.dll"))
}

unsafe extern "system" fn load_library(name: *const u16, file: HANDLE, flags: u32) -> HMODULE {
    // SAFETY: the import this replaced, with the caller's arguments.
    let module = unsafe { std::mem::transmute::<usize, LoadLibraryExWFn>(REAL_LOAD.load(Relaxed))(name, file, flags) };
    // LOAD_LIBRARY_AS_DATAFILE and the like give no code to change.
    if !module.is_null() && !name.is_null() && flags & 0x62 == 0 {
        // SAFETY: a terminated string, as the call itself needed.
        let path = unsafe { std::slice::from_raw_parts(name, (0..).take_while(|&i| *name.add(i) != 0).count()) };
        // SAFETY: GetLastError's value is the caller's to read; setup may change it only on success.
        if is_xefg(path) { setup(module); }
    }
    module
}

unsafe extern "system" fn get_proc_address(module: HMODULE, name: *const u8) -> FARPROC {
    // SAFETY: the import this replaced, with the caller's arguments.
    let real = unsafe { std::mem::transmute::<usize, GetProcAddressFn>(REAL_PROC.load(Relaxed))(module, name) };
    if real.is_none() || module as usize != loaded().original || (name as usize) < 0x10000 { return real; }
    // SAFETY: a terminated name (an ordinal is below 0x10000).
    let ours = match unsafe { std::ffi::CStr::from_ptr(name.cast()) }.to_bytes() {
        b"xefgSwapChainSetNumInterpolatedFrames" => set_interpolated as *const (),
        b"xefgSwapChainTagFrameConstants" => tag_constants as *const (),
        b"xefgSwapChainGetLastPresentStatus" => last_status as *const (),
        b"xefgSwapChainSetEnabled" => set_enabled as *const (),
        _ => return real,
    };
    // SAFETY: a function of ours with the export's signature.
    Some(unsafe { std::mem::transmute::<*const (), unsafe extern "system" fn() -> isize>(ours) })
}

/// Replaces the program's import `name` of kernel32 by `ours`, the address it had kept in `real`.
unsafe fn redirect(name: &[u8], ours: usize, real: &AtomicUsize) -> bool {
    // SAFETY: the running program's own mapped headers and import tables.
    unsafe {
        let base = GetModuleHandleW(std::ptr::null()) as usize;
        let at = |rva: usize| base + rva;
        let read = |rva: usize| std::ptr::read_unaligned(at(rva) as *const u32) as usize;
        let nt = read(0x3c);
        let (mut import, size) = (read(nt + 24 + 120), read(nt + 24 + 124));
        if import == 0 || size == 0 { return false; }
        while read(import + 12) != 0 {
            let dll = std::ffi::CStr::from_ptr(at(read(import + 12)) as *const i8).to_bytes();
            let (names, slots) = (read(import), read(import + 16));
            if names != 0 && dll.eq_ignore_ascii_case(b"kernel32.dll") {
                for i in 0.. {
                    let entry = std::ptr::read_unaligned(at(names + i * 8) as *const u64);
                    if entry == 0 { break; }
                    if entry >> 63 != 0 || std::ffi::CStr::from_ptr(at(entry as usize + 2) as *const i8).to_bytes() != name { continue; }
                    let slot = at(slots + i * 8) as *mut usize;
                    let mut old = 0;
                    if VirtualProtect(slot.cast(), 8, PAGE_READWRITE, &mut old) == 0 { return false; }
                    real.store(*slot, Relaxed);
                    AtomicUsize::from_ptr(slot).store(ours, Relaxed);
                    VirtualProtect(slot.cast(), 8, old, &mut old);
                    return true;
                }
            }
            import += 20;
        }
        false
    }
}

/// Loaded by VODKA from its `mods` folder. Only the VRAM switch and the two imports are set here; the rest
/// waits for XeFG.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllMain(_module: HMODULE, reason: u32, _reserved: *mut c_void) -> i32 {
    if reason == 1 {
        save_vram();
        // SAFETY: single-threaded here under the loader's lock; no library is loaded.
        unsafe {
            if redirect(b"GetProcAddress", get_proc_address as *const () as usize, &REAL_PROC) {
                redirect(b"LoadLibraryExW", load_library as *const () as usize, &REAL_LOAD);
            }
        }
    }
    1
}


/// The model's shaders are there, or were fetched now: only the first time XeFG is used, and for at most 30 s.
/// A slower download goes on beside the game and serves the next start.
fn have_shaders(dir: &Path, download: bool) -> bool {
    if shaders::present(dir) { return true; }
    tracing::info!(download, "first use: getting the XMX model's shaders");
    let (tell, told) = std::sync::mpsc::channel();
    let to = dir.to_path_buf();
    std::thread::spawn(move || {
        let done = shaders::fetch(&to, download);
        match &done {
            Ok(from) => tracing::info!(from, "shaders ready"),
            Err(why) => tracing::warn!(why, by_hand = shaders::ZIP_NAME, "no shaders; tried again at the next start"),
        }
        let _ = tell.send(done.is_ok());
    });
    told.recv_timeout(std::time::Duration::from_secs(30)).unwrap_or(false)
}

unsafe extern "C" { fn XemfgPortInstall(module: HMODULE) -> i32; }

fn install_port(original: HMODULE) -> bool {
    // SAFETY: port/entry.cpp's function; the known XeFG build is loaded and no context exists yet.
    unsafe { XemfgPortInstall(original) == 1 }
}

fn original(name: &std::ffi::CStr) -> usize {
    let module = loaded().original;
    if module == 0 { return 0; }
    // SAFETY: a loaded module and a terminated name.
    unsafe { GetProcAddress(module as HMODULE, name.as_ptr().cast()) }.map_or(0, |f| f as usize)
}

const MOST: u32 = 6;
/// The multiplier in use; starts at xemfg.ini's, then PageUp / PageDown or a change to that file sets it.
static WANTED: AtomicU32 = AtomicU32::new(2);

/// The next multiplier when PageUp or PageDown went down since the last frame, once per press.
fn pressed(ours: bool, down: [bool; 2], before: &mut [bool; 2], now: u32) -> Option<u32> {
    let hit = |i: usize| ours && down[i] && !before[i];
    let to = if hit(0) { Some((now + 1).min(MOST)) } else if hit(1) { Some((now - 1).max(2)) } else { None };
    *before = down;
    to
}

fn keys() -> (bool, [bool; 2]) {
    // SAFETY: plain queries; the keys count only while this process owns the foreground window.
    unsafe {
        let mut process = 0;
        GetWindowThreadProcessId(GetForegroundWindow(), &mut process);
        if process != GetCurrentProcessId() { return (false, [false; 2]); }
        let down = |key: i32| GetAsyncKeyState(key) < 0;
        (true, [down(0x21), down(0x22)])
    }
}

fn save(multiplier: u32) {
    let path = folder().join("xemfg.ini");
    let Ok(text) = std::fs::read_to_string(&path) else { return };
    let out: Vec<String> = text.lines().map(|l| {
        if l.trim_start().to_ascii_lowercase().starts_with("multiplier") { format!("multiplier = {multiplier}x") } else { l.to_owned() }
    }).collect();
    let _ = std::fs::write(path, out.join("\r\n") + "\r\n");
}

struct Live { before: [bool; 2], looked: std::time::Instant, stamp: Option<std::time::SystemTime> }

static ENABLED: AtomicU32 = AtomicU32::new(0);
static RESET: AtomicU32 = AtomicU32::new(0);

fn enable(handle: *mut c_void, on: u32) -> i32 {
    static REAL: OnceLock<usize> = OnceLock::new();
    let real = *REAL.get_or_init(|| original(c"xefgSwapChainSetEnabled"));
    // SAFETY: the original export's signature.
    unsafe { std::mem::transmute::<usize, unsafe extern "C" fn(*mut c_void, u32) -> i32>(real)(handle, on) }
}

unsafe extern "C" fn set_enabled(handle: *mut c_void, on: u32) -> i32 {
    ENABLED.store(on, Relaxed);
    enable(handle, on)
}

/// VODKA asks this right after each present, on the presenting thread: a new choice is handed to XeFG here, between
/// two frames, with generation paused around it and the history started over at the next one.
unsafe extern "C" fn last_status(handle: *mut c_void, status: *mut c_void) -> i32 {
    static REAL: OnceLock<usize> = OnceLock::new();
    static LIVE: std::sync::Mutex<Option<Live>> = std::sync::Mutex::new(None);
    let real = *REAL.get_or_init(|| original(c"xefgSwapChainGetLastPresentStatus"));
    // SAFETY: the original export's signature.
    let code = unsafe { std::mem::transmute::<usize, unsafe extern "C" fn(*mut c_void, *mut c_void) -> i32>(real)(handle, status) };
    if let Ok(mut live) = LIVE.lock() {
        let stamp = || std::fs::metadata(folder().join("xemfg.ini")).and_then(|m| m.modified()).ok();
        let live = live.get_or_insert_with(|| Live { before: [false; 2], looked: std::time::Instant::now(), stamp: stamp() });
        let (ours, down) = keys();
        let mut choice = pressed(ours, down, &mut live.before, WANTED.load(Relaxed));
        if let Some(n) = choice {
            save(n);
            live.stamp = stamp();
        } else if live.looked.elapsed().as_millis() >= 1000 {
            live.looked = std::time::Instant::now();
            let now = stamp();
            if now.is_some() && now != live.stamp {
                live.stamp = now;
                choice = std::fs::read_to_string(folder().join("xemfg.ini")).ok().map(|t| parse(&t).multiplier);
            }
        }
        if let Some(n) = choice.map(|n| n.min(loaded().most)) && WANTED.swap(n, Relaxed) != n {
            let on = ENABLED.load(Relaxed);
            if on != 0 { enable(handle, 0); }
            // SAFETY: VODKA's live context, on the thread that makes its other calls.
            unsafe { set_interpolated(handle, n - 1) };
            RESET.store(1, Relaxed);
            if on != 0 { enable(handle, on); }
        }
    }
    code
}

/// VODKA asks for 2x off Intel cards; the count in xemfg.ini is used instead. 0 (none) stays 0.
unsafe extern "C" fn set_interpolated(handle: *mut c_void, asked: u32) -> i32 {
    static REAL: OnceLock<usize> = OnceLock::new();
    let real = *REAL.get_or_init(|| original(c"xefgSwapChainSetNumInterpolatedFrames"));
    let count = if asked == 0 { 0 } else { WANTED.load(Relaxed).min(loaded().most) - 1 };
    // SAFETY: the original export's signature.
    let code = unsafe { std::mem::transmute::<usize, unsafe extern "C" fn(*mut c_void, u32) -> i32>(real)(handle, count) };
    tracing::info!(asked, count, code, "generated frames");
    code
}

const CONSTANTS: usize = 152;
const RESET_AT: usize = 144;
const RENDER_TIME_AT: usize = 148;

/// The pacer's measured render time goes to XeFG where VODKA leaves it 0, as vodka-rdna does.
unsafe extern "C" fn tag_constants(handle: *mut c_void, id: u32, constants: *const u8) -> i32 {
    static REAL: OnceLock<usize> = OnceLock::new();
    let real = *REAL.get_or_init(|| original(c"xefgSwapChainTagFrameConstants"));
    // SAFETY: the original export's signature.
    let call = unsafe { std::mem::transmute::<usize, unsafe extern "C" fn(*mut c_void, u32, *const u8) -> i32>(real) };
    let ms = xepacing::render_time_ms() as f32;
    let reset = RESET.swap(0, Relaxed) != 0;
    if constants.is_null() || (ms <= 0.0 && !reset) { return unsafe { call(handle, id, constants) }; }
    #[repr(C, align(16))]
    struct Copy([u8; CONSTANTS]);
    let mut copy = Copy([0; CONSTANTS]);
    // SAFETY: the SDK's structure of 152 bytes, whose last field is frameRenderTime.
    unsafe {
        std::ptr::copy_nonoverlapping(constants, copy.0.as_mut_ptr(), CONSTANTS);
        if reset { copy.0[RESET_AT..RENDER_TIME_AT].copy_from_slice(&1u32.to_le_bytes()); }
        if ms > 0.0 && copy.0[RENDER_TIME_AT..] == [0; 4] {
            copy.0[RENDER_TIME_AT..].copy_from_slice(&ms.to_le_bytes());
            xepacing::note_fed_frame_time(f64::from(ms));
        }
        call(handle, id, copy.0.as_ptr())
    }
}

#[cfg(test)]
mod tests {
    use super::{is_xefg, parse, pressed};

    #[test]
    fn only_xefg_is_taken() {
        let w = |s: &str| s.encode_utf16().collect::<Vec<_>>();
        assert!(is_xefg(&w(r"C:\VODKA\xess\libxess_fg.dll")) && is_xefg(&w("LIBXESS_FG.DLL")));
        assert!(!is_xefg(&w(r"C:\VODKA\xess\libxess.dll")) && !is_xefg(&w(r"C:\libxess_fg.dll\x.dll")));
    }

    #[test]
    fn defaults_are_xmx_at_3x() {
        let s = parse(super::DEFAULTS);
        assert!(s.multiplier == 3 && s.xmx && s.vram_saver && s.download);
        assert!(!parse("vram_saver = OFF ; note").vram_saver && parse("multiplier=2").vram_saver);
    }

    #[test]
    fn keys_step_once_per_press_only_in_our_window_and_stay_in_range() {
        let mut b = [false; 2];
        assert_eq!(pressed(false, [true, false], &mut b, 3), None);
        assert_eq!(pressed(true, [false; 2], &mut b, 3), None);
        assert_eq!(pressed(true, [true, false], &mut b, 3), Some(4));
        assert_eq!(pressed(true, [true, false], &mut b, 4), None);
        assert_eq!(pressed(true, [false, true], &mut b, 4), Some(3));
        b = [false; 2];
        assert_eq!(pressed(true, [true, false], &mut b, 6), Some(6));
        b = [false; 2];
        assert_eq!(pressed(true, [false, true], &mut b, 2), Some(2));
    }

    #[test]
    fn settings() {
        let s = parse("; note\nmultiplier = 4x\nmodel = intel ; compare\n");
        assert!(s.multiplier == 4 && !s.xmx);
        let s = parse("");
        assert!(s.multiplier == 3 && s.xmx);
        assert_eq!(parse("multiplier=99").multiplier, 6);
    }
}
