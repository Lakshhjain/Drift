use std::ffi::c_void;
use std::mem::*;
pub type H = usize;
pub fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
#[derive(Default, Clone, Copy)]
#[repr(C)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
#[derive(Default, Clone, Copy)]
#[repr(C)]
pub struct Rect {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}
#[repr(C)]
pub struct Class {
    pub style: u32,
    pub proc: unsafe extern "system" fn(H, u32, H, isize) -> isize,
    pub extra: i32,
    pub extra2: i32,
    pub module: H,
    pub icon: H,
    pub cursor: H,
    pub bg: H,
    pub menu: H,
    pub name: *const u16,
}
#[repr(C)]
pub struct Notify {
    pub size: u32,
    pub hwnd: H,
    pub id: u32,
    pub flags: u32,
    pub msg: u32,
    pub icon: H,
    pub tip: [u16; 128],
    pub state: u32,
    pub mask: u32,
    pub info: [u16; 256],
    pub timeout: u32,
    pub title: [u16; 64],
    pub kind: u32,
    pub rest: [u64; 3],
}
#[link(name = "user32")]
extern "system" {
    pub fn SystemParametersInfoW(action: u32, param: u32, out: *mut Rect, flags: u32) -> i32;
    pub fn WindowFromPoint(point: Point) -> H;
    pub fn GetWindowLongW(h: H, index: i32) -> i32;
    pub fn SetWindowLongW(h: H, index: i32, val: i32) -> i32;
    pub fn EnumWindows(cb: unsafe extern "system" fn(H, isize) -> i32, param: isize) -> i32;
    pub fn IsWindowVisible(h: H) -> i32;
    pub fn IsIconic(h: H) -> i32;
    pub fn GetWindowTextLengthW(h: H) -> i32;
    pub fn SetForegroundWindow(h: H) -> i32;
    pub fn SetCapture(h: H) -> H;
    pub fn ReleaseCapture() -> i32;
    pub fn RegisterClassW(c: &Class) -> u16;
    pub fn CreateWindowExW(
        e: u32,
        c: *const u16,
        n: *const u16,
        s: u32,
        x: i32,
        y: i32,
        width: i32,
        h: i32,
        parent: H,
        menu: H,
        m: H,
        data: H,
    ) -> H;
    pub fn DefWindowProcW(h: H, m: u32, a: H, b: isize) -> isize;
    pub fn PostQuitMessage(x: i32);
    pub fn PostMessageW(h: H, m: u32, a: H, b: isize) -> i32;
    pub fn GetMessageW(p: *mut [u64; 8], h: H, a: u32, b: u32) -> i32;
    pub fn DispatchMessageW(p: *const [u64; 8]) -> isize;
    pub fn LoadCursorW(h: H, n: H) -> H;
    pub fn LoadIconW(h: H, n: H) -> H;
    pub fn SetCursor(c: H) -> H;
    pub fn SetTimer(h: H, id: H, ms: u32, cb: H) -> H;
    pub fn GetCursorPos(p: &mut Point) -> i32;
    pub fn GetSystemMetrics(id: i32) -> i32;
    pub fn ShowWindow(h: H, n: i32) -> i32;
    pub fn SetWindowPos(h: H, after: H, x: i32, y: i32, cx: i32, cy: i32, f: u32) -> i32;
    pub fn UpdateLayeredWindow(
        h: H,
        d: H,
        pt: &Point,
        sz: &Point,
        src: H,
        p: &Point,
        key: u32,
        blend: &[u8; 4],
        flags: u32,
    ) -> i32;
    pub fn RegisterHotKey(h: H, id: i32, mods: u32, k: u32) -> i32;
    pub fn GetForegroundWindow() -> H;
    pub fn GetWindowThreadProcessId(h: H, pid: &mut u32) -> u32;
    pub fn GetWindowRect(h: H, r: &mut Rect) -> i32;
    pub fn GetClassNameW(h: H, n: *mut u16, c: i32) -> i32;
    pub fn GetLastInputInfo(i: &mut [u32; 2]) -> i32;
    pub fn SetProcessDpiAwarenessContext(d: isize) -> i32;
    pub fn GetDpiForSystem() -> u32;
    pub fn MessageBeep(t: u32) -> i32;
    pub fn FindWindowW(c: *const u16, n: H) -> H;
    pub fn DestroyWindow(h: H) -> i32;
    pub fn CreateIcon(m: H, x: i32, y: i32, p: u8, b: u8, a: *const u8, c: *const u8) -> H;
    pub fn GetAsyncKeyState(k: i32) -> i16;
    pub fn GetDC(h: H) -> H;
    pub fn ReleaseDC(h: H, dc: H) -> i32;
    pub fn GetWindowDC(h: H) -> H;
    pub fn RegisterWindowMessageW(s: *const u16) -> u32;
}
#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(n: H) -> H;
    pub fn GetTickCount64() -> u64;
    pub fn GetLocalTime(t: &mut [u16; 8]);
    pub fn OpenProcess(m: u32, i: i32, p: u32) -> H;
    pub fn CloseHandle(h: H) -> i32;
    pub fn QueryFullProcessImageNameW(h: H, f: u32, b: *mut u16, n: &mut u32) -> i32;
    pub fn GetTimeZoneInformation(p: *mut [u32; 44]) -> u32;
    pub fn FileTimeToLocalFileTime(src: &u64, dst: &mut u64) -> i32;
    pub fn FileTimeToSystemTime(src: &u64, dst: &mut [u16; 8]) -> i32;
}
#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(a: u32, n: &Notify) -> i32;
    pub fn ShellExecuteW(h: H, op: H, path: *const u16, args: H, dir: H, show: i32) -> isize;
    pub fn DragQueryFileW(drop: H, i: u32, p: *mut u16, n: u32) -> u32;
    pub fn DragFinish(drop: H);
    pub fn DragAcceptFiles(h: H, v: i32);
    pub fn SHParseDisplayName(name: *const u16, ctx: H, pid: &mut H, attr: u32, out: H) -> i32;
    pub fn SHCreateDataObject(
        parent: H,
        n: u32,
        pidl: &H,
        inner: H,
        iid: &Guid,
        out: &mut H,
    ) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    pub fn CreateDIBSection(h: H, bi: &[i32; 11], usage: u32, p: &mut H, sec: H, off: u32) -> H;
    pub fn CreateCompatibleDC(h: H) -> H;
    pub fn SelectObject(dc: H, o: H) -> H;
    pub fn DeleteObject(o: H) -> i32;
    pub fn DeleteDC(dc: H) -> i32;
}
#[link(name = "ole32")]
extern "system" {
    pub fn OleInitialize(x: H) -> i32;
    pub fn OleUninitialize();
    pub fn RegisterDragDrop(h: H, d: H) -> i32;
    pub fn RevokeDragDrop(h: H) -> i32;
    pub fn ReleaseStgMedium(m: &mut [H; 3]);
    pub fn DoDragDrop(obj: H, source: H, e: u32, r: &mut u32) -> i32;
    pub fn CoTaskMemFree(m: H);
}
#[link(name = "shlwapi", kind = "dylib")]
extern "system" {
    pub fn SHCreateMemStream(p: *const u8, n: u32) -> H;
}
#[link(name = "combase", kind = "dylib")]
extern "system" {
    pub fn RoInitialize(t: i32) -> i32;
    pub fn RoUninitialize();
    pub fn RoGetActivationFactory(s: H, g: &Guid, v: &mut H) -> i32;
    pub fn WindowsCreateString(s: *const u16, n: u32, h: &mut H) -> i32;
    pub fn WindowsDeleteString(h: H) -> i32;
    pub fn WindowsGetStringRawBuffer(h: H, n: &mut u32) -> *const u16;
}
#[derive(Eq, PartialEq, Clone, Copy)]
#[repr(C)]
pub struct Guid(pub u32, pub u16, pub u16, pub [u8; 8]);
pub const fn guid(x: u128) -> Guid {
    Guid(
        (x >> 96) as u32,
        (x >> 80) as u16,
        (x >> 64) as u16,
        (x as u64).to_be_bytes(),
    )
}
pub unsafe fn slot<T: Copy>(h: H, i: usize) -> T {
    transmute_copy(&*(*(h as *const *const H)).add(i))
}
pub unsafe fn release(h: H) {
    if h != 0 {
        slot::<extern "system" fn(H) -> u32>(h, 2)(h);
    }
}
pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
pub fn local(epoch: u64) -> [u16; 8] {
    unsafe {
        let mut f = 0;
        let mut t = [0; 8];
        FileTimeToLocalFileTime(&((epoch + 11644473600) * 10000000), &mut f);
        FileTimeToSystemTime(&f, &mut t);
        t
    }
}
pub fn clock(epoch: u64) -> String {
    let t = local(epoch);
    wall_time(t[4], t[5])
}
pub fn wall_time(hour: u16, minute: u16) -> String {
    let h = match hour % 12 {
        0 => 12,
        n => n,
    };
    format!(
        "{}:{:02} {}",
        h,
        minute,
        if hour >= 12 { "PM" } else { "AM" }
    )
}
pub fn open(path: &str) -> bool {
    unsafe { ShellExecuteW(0, 0, w(path).as_ptr(), 0, 0, 1) > 32 }
}
pub fn reveal(path: &str) -> bool {
    unsafe {
        ShellExecuteW(
            0,
            0,
            w("explorer.exe").as_ptr(),
            w(&format!("/select,\"{}\"", path)).as_ptr() as H,
            0,
            1,
        ) > 32
    }
}
pub fn copy_text(dst: &mut [u16], s: &str) {
    for (d, c) in dst.iter_mut().zip(s.encode_utf16()) {
        *d = c
    }
}
pub unsafe fn tray(h: H, icon: H, action: u32, title: &str, body: &str) {
    let mut n: Notify = zeroed();
    n.size = size_of::<Notify>() as u32;
    n.hwnd = h;
    n.id = 1;
    n.icon = icon;
    n.msg = 0x8001;
    n.flags = 7;
    copy_text(
        &mut n.tip,
        "Drift 1.4  |  Click to toggle  /  Right-click for settings",
    );
    if !title.is_empty() {
        n.flags |= 16;
        copy_text(&mut n.title, title);
        copy_text(&mut n.info, body);
        n.kind = 1;
    }
    Shell_NotifyIconW(action, &n);
}
pub unsafe fn foreground(track: bool) -> (String, bool) {
    let h = GetForegroundWindow();
    let mut p = 0;
    GetWindowThreadProcessId(h, &mut p);
    let mut r = Rect::default();
    GetWindowRect(h, &mut r);
    let mut cn = [0; 128];
    let count = GetClassNameW(h, cn.as_mut_ptr(), 128).max(0) as usize;
    let class = String::from_utf16_lossy(&cn[..count]);
    if matches!(
        class.as_str(),
        "Progman" | "WorkerW" | "Shell_TrayWnd" | "Windows.UI.Core.CoreWindow" | "DriftNotch"
    ) {
        return (String::new(), false);
    }
    let full = r.l <= 0
        && r.t <= 0
        && r.r >= GetSystemMetrics(0)
        && r.b >= GetSystemMetrics(1)
        && r.t == 0
        && r.l == 0;
    if !track {
        return (String::new(), full);
    }
    let mut i = [8, 0];
    GetLastInputInfo(&mut i);
    if (GetTickCount64() as u32).wrapping_sub(i[1]) > 60000 || p == std::process::id() {
        return (String::new(), full);
    }
    let q = OpenProcess(0x1000, 0, p);
    if q == 0 {
        return (String::new(), full);
    }
    let mut path = [0; 1024];
    let mut n = 1024;
    let ok = QueryFullProcessImageNameW(q, 0, path.as_mut_ptr(), &mut n);
    CloseHandle(q);
    if ok == 0 {
        return (String::new(), full);
    }
    let s = String::from_utf16_lossy(&path[..n as usize]);
    let a = s.rsplit('\\').next().unwrap_or("").trim_end_matches(".exe");
    (
        if matches!(a, "LockApp" | "LogonUI" | "SearchHost") {
            String::new()
        } else {
            a.to_string()
        },
        full,
    )
}

// A maximized window can extend past the display by its resize borders.
// Test for intersection with the strip, excluding desktop and shell surfaces.
pub fn overlaps_strip(r: Rect, screen: i32, half: i32, height: i32) -> bool {
    r.l < screen / 2 + half && r.r > screen / 2 - half && r.t < height && r.b > 0
}
pub unsafe fn work_area() -> Rect {
    let mut r = Rect::default();
    if SystemParametersInfoW(48, 0, &mut r, 0) == 0 || r.r <= r.l || r.b <= r.t {
        r = Rect {
            l: 0,
            t: 0,
            r: GetSystemMetrics(0),
            b: GetSystemMetrics(1),
        };
    }
    r
}
pub unsafe fn switch_to(app: &str) -> bool {
    struct Search<'a> {
        name: &'a str,
        found: H,
    }
    unsafe extern "system" fn check(h: H, arg: isize) -> i32 {
        let search = &mut *(arg as *mut Search<'_>);
        if IsWindowVisible(h) == 0
            || GetWindowTextLengthW(h) == 0
            || GetWindowLongW(h, -20) & 0x80 != 0
        {
            return 1;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(h, &mut pid);
        if pid == std::process::id() {
            return 1;
        }
        let proc = OpenProcess(0x1000, 0, pid);
        if proc == 0 {
            return 1;
        }
        let mut buf = [0u16; 1024];
        let mut n = 1024;
        let ok = QueryFullProcessImageNameW(proc, 0, buf.as_mut_ptr(), &mut n);
        CloseHandle(proc);
        if ok != 0 {
            let path = String::from_utf16_lossy(&buf[..n as usize]);
            let name = path
                .rsplit(char::from(92))
                .next()
                .unwrap_or("")
                .trim_end_matches(".exe");
            if name.eq_ignore_ascii_case(search.name) {
                search.found = h;
                return 0;
            }
        }
        1
    }
    let mut search = Search {
        name: app,
        found: 0,
    };
    EnumWindows(check, &mut search as *mut _ as isize);
    if search.found == 0 {
        return false;
    }
    if IsIconic(search.found) != 0 {
        ShowWindow(search.found, 9);
    }
    SetForegroundWindow(search.found) != 0 || GetForegroundWindow() == search.found
}
pub unsafe fn strip_covered(strip: Rect) -> bool {
    let hwnd = GetForegroundWindow();
    if hwnd == 0 {
        return false;
    }
    let mut r = Rect::default();
    if GetWindowRect(hwnd, &mut r) == 0
        || r.l >= strip.r
        || r.r <= strip.l
        || r.t >= strip.b
        || r.b <= strip.t
    {
        return false;
    }
    let mut cn = [0u16; 128];
    let n = GetClassNameW(hwnd, cn.as_mut_ptr(), 128).max(0) as usize;
    !matches!(
        String::from_utf16_lossy(&cn[..n]).as_str(),
        "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "DriftNotch"
            | "DriftCheck"
    )
}
