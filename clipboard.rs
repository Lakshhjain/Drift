//! Local, opt-in text history. Read only a new clipboard sequence while enabled.
use super::*;
use std::ptr::null_mut;

#[repr(C)]
struct Blob {
    len: u32,
    data: *mut u8,
}
#[link(name = "crypt32", kind = "raw-dylib")]
extern "system" {
    fn CryptProtectData(
        src: &Blob,
        desc: H,
        entropy: H,
        reserved: H,
        prompt: H,
        flags: u32,
        dst: &mut Blob,
    ) -> i32;
    fn CryptUnprotectData(
        src: &Blob,
        desc: H,
        entropy: H,
        reserved: H,
        prompt: H,
        flags: u32,
        dst: &mut Blob,
    ) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn LocalFree(p: H) -> H;
    fn GlobalLock(p: H) -> *mut u16;
    fn GlobalUnlock(p: H) -> i32;
    fn GlobalSize(p: H) -> usize;
    fn GlobalFree(p: H) -> H;
    fn GlobalAlloc(flags: u32, n: usize) -> H;
}
#[link(name = "user32")]
extern "system" {
    fn GetClipboardSequenceNumber() -> u32;
    fn GetClipboardOwner() -> H;
    fn RegisterClipboardFormatW(name: *const u16) -> u32;
    fn IsClipboardFormatAvailable(fmt: u32) -> i32;
    fn OpenClipboard(hwnd: H) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn GetClipboardData(fmt: u32) -> H;
    fn SetClipboardData(fmt: u32, h: H) -> H;
}

const TEXT: u32 = 13;
const LIMIT: usize = 16384;
const FILE: &str = "clips.bin";
fn protect(bytes: &[u8], encrypt: bool) -> Option<Vec<u8>> {
    let src = Blob {
        len: bytes.len().try_into().ok()?,
        data: bytes.as_ptr() as *mut u8,
    };
    let mut dst = Blob {
        len: 0,
        data: null_mut(),
    };
    unsafe {
        let ok = if encrypt {
            CryptProtectData(&src, 0, 0, 0, 0, 1, &mut dst)
        } else {
            CryptUnprotectData(&src, 0, 0, 0, 0, 1, &mut dst)
        };
        if ok == 0 || dst.data.is_null() {
            return None;
        }
        let out = std::slice::from_raw_parts(dst.data, dst.len as usize).to_vec();
        LocalFree(dst.data as H);
        Some(out)
    }
}

#[derive(Default, Debug, PartialEq)]
pub struct Entry {
    pub text: String,
    pub pinned: bool,
}
#[derive(Default)]
pub struct History {
    pub enabled: bool,
    pub items: Vec<Entry>,
    pub error: bool,
    pub confirm: u64,
    sequence: u32,
    exclusions: Vec<u32>,
}

fn sensitive(app: &str) -> bool {
    let lower = app.to_ascii_lowercase();
    [
        "keepass",
        "bitwarden",
        "1password",
        "dashlane",
        "lastpass",
        "nordpass",
        "protonpass",
        "proton pass",
        "enpass",
        "roboform",
        "keeper",
        "passwordsafe",
    ]
    .iter()
    .any(|n| lower.contains(*n))
}
impl History {
    pub fn set(&mut self, dir: &Path, on: bool) {
        self.enabled = on;
        self.items.clear();
        self.error = false;
        self.confirm = 0;
        if !on {
            return;
        }
        unsafe {
            self.sequence = GetClipboardSequenceNumber();
            self.exclusions = [
                "ExcludeClipboardContentFromMonitorProcessing",
                "CanIncludeInClipboardHistory",
                "Clipboard Viewer Ignore",
                "Clipboard History Ignore",
                "ExcludeClipboardContentFromHistory",
            ]
            .iter()
            .map(|name| RegisterClipboardFormatW(w(name).as_ptr()))
            .collect();
        }
        let path = dir.join(FILE);
        if path.exists() {
            if let Some(entries) = fs::read(path)
                .ok()
                .filter(|v| v.len() < 2400000)
                .and_then(|bytes| protect(&bytes, false))
                .and_then(|buf| Self::decode(&buf))
            {
                self.items = entries;
            } else {
                self.error = true;
            }
        }
    }
    fn decode(data: &[u8]) -> Option<Vec<Entry>> {
        let mut list = Vec::new();
        let mut buf = data.strip_prefix(b"DR1")?;
        while !buf.is_empty() {
            let pin = *buf.first()?;
            let n = u32::from_le_bytes(buf.get(1..5)?.try_into().ok()?) as usize;
            if n > LIMIT * 3 || list.len() >= 30 || pin > 1 {
                return None;
            }
            let text = std::str::from_utf8(buf.get(5..5 + n)?).ok()?.to_string();
            list.push(Entry {
                text,
                pinned: pin == 1,
            });
            buf = &buf[5 + n..];
        }
        Some(list)
    }
    pub fn persist(&mut self, dir: &Path) -> bool {
        let file = dir.join(FILE);
        let tmp = dir.join("clips.tmp");
        if self.items.is_empty() {
            for p in [&tmp, &file] {
                if let Err(e) = fs::remove_file(p) {
                    if e.kind() != std::io::ErrorKind::NotFound {
                        return false;
                    }
                }
            }
            self.error = false;
            return true;
        }
        let mut buf = b"DR1".to_vec();
        for e in &self.items {
            buf.push(e.pinned as u8);
            buf.extend_from_slice(&(e.text.len() as u32).to_le_bytes());
            buf.extend_from_slice(e.text.as_bytes());
        }
        let Some(cipher) = protect(&buf, true) else {
            return false;
        };
        let ok = fs::write(&tmp, cipher)
            .and_then(|_| fs::rename(&tmp, &file))
            .is_ok();
        if !ok {
            let _ = fs::remove_file(tmp);
        }
        ok
    }
    fn insert(&mut self, text: String) -> bool {
        if text.trim().is_empty() || text.encode_utf16().count() > LIMIT {
            return false;
        }
        if self.items.iter().any(|e| e.pinned && e.text == text) {
            return false;
        }
        self.items.retain(|e| e.text != text);
        let i = self.items.partition_point(|e| e.pinned);
        self.items.insert(
            i,
            Entry {
                text,
                pinned: false,
            },
        );
        self.items.truncate(30);
        true
    }
    pub fn pin(&mut self, i: usize) -> bool {
        if i >= self.items.len() {
            return false;
        }
        if !self.items[i].pinned && self.items.iter().filter(|e| e.pinned).count() >= 10 {
            return false;
        }
        let mut e = self.items.remove(i);
        e.pinned = !e.pinned;
        let pos = if e.pinned {
            0
        } else {
            self.items.partition_point(|e| e.pinned)
        };
        self.items.insert(pos, e);
        true
    }
    pub fn poll(&mut self, h: H) -> bool {
        if !self.enabled || self.error {
            return false;
        }
        unsafe {
            let seq = GetClipboardSequenceNumber();
            if seq == 0 || seq == self.sequence {
                return false;
            }
            if OpenClipboard(h) == 0 {
                return false;
            }
            self.sequence = GetClipboardSequenceNumber();
            let text = self.read(h);
            CloseClipboard();
            text.is_some_and(|s| self.insert(s))
        }
    }
    unsafe fn read(&self, h: H) -> Option<String> {
        let owner = GetClipboardOwner();
        if owner == h
            || IsClipboardFormatAvailable(TEXT) == 0
            || self
                .exclusions
                .iter()
                .any(|&fmt| fmt == 0 || IsClipboardFormatAvailable(fmt) != 0)
        {
            return None;
        }
        for window in [owner, GetForegroundWindow()] {
            if let Some(path) = window_path(window) {
                if sensitive(&app_name(&path)) {
                    return None;
                }
            }
        }
        let mem = GetClipboardData(TEXT);
        if mem == 0 {
            return None;
        }
        let len = GlobalSize(mem) / 2;
        if len == 0 {
            return None;
        }
        let ptr = GlobalLock(mem);
        if ptr.is_null() {
            return None;
        }
        let data = std::slice::from_raw_parts(ptr, len.min(LIMIT + 1));
        let text = data
            .iter()
            .position(|&c| c == 0)
            .and_then(|i| String::from_utf16(&data[..i]).ok());
        GlobalUnlock(mem);
        text
    }
    pub fn copy(&mut self, h: H, i: usize) -> bool {
        let Some(e) = self.items.get(i) else {
            return false;
        };
        let data = w(&e.text);
        unsafe {
            let mem = GlobalAlloc(0x42, data.len() * 2);
            if mem == 0 {
                return false;
            }
            let dst = GlobalLock(mem);
            if dst.is_null() {
                GlobalFree(mem);
                return false;
            }
            std::ptr::copy_nonoverlapping(data.as_ptr(), dst, data.len());
            GlobalUnlock(mem);
            if OpenClipboard(h) == 0 {
                GlobalFree(mem);
                return false;
            }
            let ok = EmptyClipboard() != 0 && SetClipboardData(TEXT, mem) != 0;
            self.sequence = GetClipboardSequenceNumber();
            CloseClipboard();
            if !ok {
                GlobalFree(mem);
            }
            ok
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pin_bound_and_duplicates() {
        let mut h = History::default();
        assert!(!h.insert(" ".into()));
        assert!(!h.insert("a".repeat(LIMIT + 1)));
        h.insert("keep".into());
        assert!(h.pin(0));
        for i in 0..45 {
            h.insert(i.to_string());
        }
        assert!(!h.insert("keep".into()));
        h.insert("39".into());
        assert_eq!(h.items[0].text, "keep");
        assert_eq!(h.items[1].text, "39");
        assert_eq!(h.items.len(), 30);
        assert!(sensitive("KeePassXC"));
        assert!(sensitive("1Password"));
        assert!(!sensitive("Code"));
    }
    #[test]
    fn encrypted_round_trip() {
        let dir =
            std::env::temp_dir().join(format!("drift-test-clip-{}-{}", std::process::id(), ms()));
        fs::create_dir_all(&dir).unwrap();
        let mut h = History::default();
        h.insert("synthetic text\n\t�".into());
        h.pin(0);
        assert!(h.persist(&dir));
        let data = fs::read(dir.join(FILE)).unwrap();
        assert!(!data.windows(9).any(|b| b == b"synthetic"));
        let mut loaded = History::default();
        loaded.set(&dir, true);
        assert_eq!(loaded.items, h.items);
        loaded.items.clear();
        assert!(loaded.persist(&dir));
        assert!(!dir.join(FILE).exists());
        let _ = fs::remove_dir(dir);
    }
}
