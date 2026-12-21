//! The 54 shaders the ported model needs. They derive from Intel's XeSS SDK, so they do not come with the mod: once,
//! the first time XeFG is used, they are taken out of MFG-Unlocker's pinned v1.7.0 release (downloaded, or the ZIP put
//! by hand in the mod's folder). The archive, the DLL in it, the list and every shader are checked by SHA-256, and
//! nothing downloaded is ever run or loaded as code.

use std::collections::HashMap;
use std::path::Path;
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};
use windows_sys::Win32::Networking::WinHttp::*;

const HOST: &str = "github.com";
const PATH: &str = "/dashdogy/MFG-Unlocker/releases/download/v1.7.0/MFGUnlocker-v1.7.0.zip";
pub(crate) const ZIP_NAME: &str = "MFGUnlocker-v1.7.0.zip";
const ZIP_SHA256: &str = "5bd19d03288e1ece1d0bb2030ac072b36758045028da192044dcaad73fd901dd";
const DLL_SHA256: &str = "e6b6e6b70a6ed3af839c9647a32fc22660ae6b2d655062c5c072246c91fc10c7";
const LIST_SHA256: &str = "d74bd783d29280ed372653701ce9b0395362e381faace1213206e0bdd9bfc9e5";
const COUNT: usize = 54;
const MOST_BYTES: usize = 32 << 20;
const FOLDER: &str = "xefg_mfg_programs";
const ORIGIN: &str = "Shaders taken from MFG-Unlocker v1.7.0 by dashdogy (https://github.com/dashdogy/MFG-Unlocker).\r\nThey derive from Intel's XeSS SDK and remain subject to Intel's license terms for it.\r\n";

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

fn list(text: &[u8]) -> Result<Vec<(String, String)>, String> {
    if sha256(text) != LIST_SHA256 { return Err("the shader list is not the pinned one".into()); }
    let rows: Vec<_> = String::from_utf8_lossy(text).lines()
        .filter_map(|l| l.trim_end().split_once('\t').map(|(k, h)| (k.to_owned(), h.to_owned())))
        .filter(|(k, _)| !k.is_empty() && k.bytes().all(|c| c.is_ascii_digit())).collect();
    if rows.len() == COUNT { Ok(rows) } else { Err(format!("{} shaders listed", rows.len())) }
}

/// All of them are in `dir` and are the pinned ones.
pub(crate) fn present(dir: &Path) -> bool {
    let dir = dir.join(FOLDER);
    let Ok(rows) = std::fs::read(dir.join("programs.tsv")).map_err(|e| e.to_string()).and_then(|t| list(&t)) else { return false };
    rows.iter().all(|(key, hash)| std::fs::read(dir.join(format!("{key}.dxil"))).is_ok_and(|b| sha256(&b) == *hash))
}

/// Puts them in `dir`; says where they came from.
pub(crate) fn fetch(dir: &Path, download: bool) -> Result<&'static str, String> {
    let by_hand = std::fs::read(dir.join(ZIP_NAME)).ok().filter(|z| sha256(z) == ZIP_SHA256);
    let (zip, from) = match by_hand {
        Some(zip) => (zip, "the ZIP in the mod's folder"),
        None if download => (get(HOST, PATH)?, "GitHub"),
        None => return Err(format!("download = off and no {ZIP_NAME} in the mod's folder")),
    };
    write(dir, &extract(&zip)?)?;
    Ok(from)
}

type Files = Vec<(String, Vec<u8>)>;

fn extract(zip: &[u8]) -> Result<Files, String> {
    if sha256(zip) != ZIP_SHA256 { return Err(format!("the download is not the pinned release ({} bytes)", zip.len())); }
    let dll = unzip(zip, b"MFGUnlocker.dll").ok_or("MFGUnlocker.dll is not in the ZIP")?;
    if sha256(&dll) != DLL_SHA256 { return Err("MFGUnlocker.dll is not the pinned one".into()); }
    let mut found = HashMap::new();
    for data in resources(&dll).ok_or("MFGUnlocker.dll's resources cannot be read")? { found.entry(sha256(data)).or_insert(data); }
    let text = *found.get(LIST_SHA256).ok_or("the shader list is missing")?;
    let mut files: Files = Vec::with_capacity(COUNT + 2);
    for (key, hash) in list(text)? {
        files.push((format!("{key}.dxil"), found.get(&hash).ok_or_else(|| format!("shader {key} is missing"))?.to_vec()));
    }
    files.push(("ORIGIN.txt".into(), ORIGIN.into()));
    // Last: without the list the set does not count as present.
    files.push(("programs.tsv".into(), text.to_vec()));
    Ok(files)
}

fn write(dir: &Path, files: &Files) -> Result<(), String> {
    let to = dir.join(FOLDER);
    std::fs::create_dir_all(&to).map_err(|e| format!("{}: {e}", to.display()))?;
    for (name, bytes) in files {
        std::fs::write(to.join(name), bytes).map_err(|e| format!("{name}: {e}"))?;
    }
    if present(dir) { Ok(()) } else { Err("the written shaders do not verify".into()) }
}

fn u16_at(b: &[u8], at: usize) -> Option<usize> { Some(u16::from_le_bytes(b.get(at..at.checked_add(2)?)?.try_into().ok()?) as usize) }
fn u32_at(b: &[u8], at: usize) -> Option<usize> { Some(u32::from_le_bytes(b.get(at..at.checked_add(4)?)?.try_into().ok()?) as usize) }

fn unzip(zip: &[u8], name: &[u8]) -> Option<Vec<u8>> {
    let end = (0..=zip.len().checked_sub(22)?).rev().find(|&i| zip[i..].starts_with(b"PK\x05\x06"))?;
    let mut at = u32_at(zip, end + 16)?;
    for _ in 0..u16_at(zip, end + 10)? {
        if !zip.get(at..)?.starts_with(b"PK\x01\x02") { return None; }
        let (method, packed, size) = (u16_at(zip, at + 10)?, u32_at(zip, at + 20)?, u32_at(zip, at + 24)?);
        let (named, extra, note, local) = (u16_at(zip, at + 28)?, u16_at(zip, at + 30)?, u16_at(zip, at + 32)?, u32_at(zip, at + 42)?);
        if zip.get(at + 46..at + 46 + named)? == name {
            let start = local + 30 + u16_at(zip, local + 26)? + u16_at(zip, local + 28)?;
            let data = zip.get(start..start.checked_add(packed)?)?;
            return match method {
                0 => Some(data.to_vec()),
                8 if size <= MOST_BYTES => miniz_oxide::inflate::decompress_to_vec_with_limit(data, size).ok(),
                _ => None,
            };
        }
        at += 46 + named + extra + note;
    }
    None
}

/// The raw data (RCDATA) resources of a 64-bit PE file, read as plain bytes.
fn resources(pe: &[u8]) -> Option<Vec<&[u8]>> {
    let nt = u32_at(pe, 0x3c)?;
    if !pe.get(nt..)?.starts_with(b"PE\0\0") || u16_at(pe, nt + 24)? != 0x20b { return None; }
    let sections = nt + 24 + u16_at(pe, nt + 20)?;
    let count = u16_at(pe, nt + 6)?;
    let place = |rva: usize| (0..count).find_map(|i| {
        let s = sections + i * 40;
        let (size, start, raw) = (u32_at(pe, s + 16)?, u32_at(pe, s + 12)?, u32_at(pe, s + 20)?);
        (rva >= start && rva - start < size).then(|| rva - start + raw)
    });
    let root = place(u32_at(pe, nt + 24 + 112 + 16)?)?;
    let entries = |dir: usize| -> Option<Vec<(usize, usize)>> {
        (0..u16_at(pe, dir + 12)? + u16_at(pe, dir + 14)?).map(|i| Some((u32_at(pe, dir + 16 + i * 8)?, u32_at(pe, dir + 20 + i * 8)?))).collect()
    };
    let below = |at: usize| root + (at & 0x7fff_ffff);
    let mut out = Vec::new();
    for (kind, names) in entries(root)? {
        if kind != 10 { continue; }
        for (_, languages) in entries(below(names))? {
            for (_, leaf) in entries(below(languages))? {
                let (start, size) = (place(u32_at(pe, below(leaf))?)?, u32_at(pe, below(leaf) + 4)?);
                out.push(pe.get(start..start.checked_add(size)?)?);
            }
        }
    }
    Some(out)
}

struct Internet(*mut core::ffi::c_void);
impl Drop for Internet {
    fn drop(&mut self) {
        // SAFETY: a handle this owns, closed once.
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

fn get(host: &str, path: &str) -> Result<Vec<u8>, String> {
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let failed = |what: &str| format!("{what}: {}", std::io::Error::last_os_error());
    let own = |h: *mut core::ffi::c_void, what: &str| if h.is_null() { Err(failed(what)) } else { Ok(Internet(h)) };
    let until = Instant::now() + Duration::from_secs(60);
    // SAFETY: terminated strings and live handles; each buffer is as long as said.
    unsafe {
        let session = own(WinHttpOpen(wide("XeFG-XMX").as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, std::ptr::null(), std::ptr::null(), 0), "internet")?;
        WinHttpSetTimeouts(session.0, 5000, 5000, 8000, 8000);
        let connection = own(WinHttpConnect(session.0, wide(host).as_ptr(), 443, 0), "connection")?;
        let request = own(WinHttpOpenRequest(connection.0, wide("GET").as_ptr(), wide(path).as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null(), WINHTTP_FLAG_SECURE), "request")?;
        if WinHttpSendRequest(request.0, std::ptr::null(), 0, std::ptr::null(), 0, 0, 0) == 0
            || WinHttpReceiveResponse(request.0, std::ptr::null_mut()) == 0 { return Err(failed("no answer")); }
        let (mut status, mut size) = (0u32, 4u32);
        WinHttpQueryHeaders(request.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, std::ptr::null(), (&raw mut status).cast(), &mut size, std::ptr::null_mut());
        if status != 200 { return Err(format!("the server answered {status}")); }
        let mut out = Vec::new();
        let mut part = vec![0u8; 1 << 16];
        loop {
            let mut got = 0;
            if WinHttpReadData(request.0, part.as_mut_ptr().cast(), part.len() as u32, &mut got) == 0 { return Err(failed("download")); }
            if got == 0 { return Ok(out); }
            out.extend_from_slice(&part[..got as usize]);
            if out.len() > MOST_BYTES || Instant::now() > until { return Err("the download is too big or too slow".into()); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn broken_input_is_refused_without_a_panic() {
        assert!(extract(b"PK\x05\x06 not it").is_err());
        for bytes in [&b""[..], b"PK\x05\x06", &[0xff; 200], &[0; 64]] {
            assert!(unzip(bytes, b"MFGUnlocker.dll").is_none() && resources(bytes).is_none());
        }
        assert!(list(b"1\t2\n").is_err() && !present(Path::new("no such folder")));
    }

    #[test]
    fn no_network_is_an_error() {
        assert!(get("no-such-host.invalid", "/").is_err());
    }

    /// Needs the release: `set XEFG_TEST_ZIP=...\MFGUnlocker-v1.7.0.zip`.
    #[test]
    fn the_pinned_release_gives_every_shader_and_a_cut_one_none() {
        let Some(zip) = std::env::var_os("XEFG_TEST_ZIP").and_then(|p| std::fs::read(p).ok()) else { return };
        assert!(extract(&zip[..zip.len() - 1]).is_err());
        let dir = std::env::temp_dir().join(format!("xefg-xmx-test-{}", std::process::id()));
        write(&dir, &extract(&zip).unwrap()).unwrap();
        assert!(present(&dir));
        std::fs::write(dir.join(FOLDER).join("34510306390392534204181.dxil"), b"x").unwrap();
        assert!(!present(&dir));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
