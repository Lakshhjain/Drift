use super::win::*;
use std::path::PathBuf;
const DATA: Guid = guid(0x0000010e_0000_0000_c000_000000000046);
const TARGET: Guid = guid(0x00000122_0000_0000_c000_000000000046);
const SOURCE: Guid = guid(0x00000121_0000_0000_c000_000000000046);
const UNKNOWN: Guid = guid(0x00000000_0000_0000_c000_000000000046);
#[repr(C)]
struct Object {
    vt: *const H,
    hwnd: H,
    id: Guid,
    accept: bool,
}
unsafe extern "system" fn query(o: &Object, id: &Guid, p: &mut H) -> i32 {
    if *id == o.id || *id == UNKNOWN {
        *p = o as *const _ as H;
        0
    } else {
        *p = 0;
        0x80004002u32 as i32
    }
}
extern "system" fn count(_: H) -> u32 {
    1
}
#[repr(C)]
struct Format {
    cf: u16,
    pt: H,
    aspect: u32,
    index: i32,
    ty: u32,
}
const FILES: Format = Format {
    cf: 15,
    pt: 0,
    aspect: 1,
    index: -1,
    ty: 1,
};
unsafe extern "system" fn enter(o: &mut Object, d: H, _: u32, _: i64, e: &mut u32) -> i32 {
    o.accept = d != 0 && slot::<extern "system" fn(H, &Format) -> i32>(d, 5)(d, &FILES) >= 0;
    *e = if o.accept { *e & 1 } else { 0 };
    if o.accept {
        PostMessageW(o.hwnd, 0x8002, 1, 0);
    }
    0
}
unsafe extern "system" fn over(o: &Object, _: u32, _: i64, e: &mut u32) -> i32 {
    *e = if o.accept { *e & 1 } else { 0 };
    0
}
unsafe extern "system" fn leave(o: &Object) -> i32 {
    PostMessageW(o.hwnd, 0x8002, 0, 0);
    0
}
pub unsafe fn paths(d: H) -> Vec<PathBuf> {
    let mut v = vec![];
    for i in 0..DragQueryFileW(d, u32::MAX, std::ptr::null_mut(), 0).min(200) {
        let n = DragQueryFileW(d, i, std::ptr::null_mut(), 0) + 1;
        let mut b = vec![0; n as usize];
        let r = DragQueryFileW(d, i, b.as_mut_ptr(), n);
        if r > 0 {
            v.push(PathBuf::from(String::from_utf16_lossy(&b[..r as usize])))
        }
    }
    v
}
unsafe extern "system" fn drop_files(o: &Object, d: H, _: u32, _: i64, e: &mut u32) -> i32 {
    let mut m = [0; 3];
    *e = 0;
    if o.accept
        && d != 0
        && slot::<extern "system" fn(H, &Format, &mut [H; 3]) -> i32>(d, 3)(d, &FILES, &mut m) >= 0
    {
        let files = paths(m[1]);
        ReleaseStgMedium(&mut m);
        if !files.is_empty() {
            super::DROPPED.with(|v| v.borrow_mut().extend(files));
            PostMessageW(o.hwnd, 0x8003, 0, 0);
            *e = 1;
        }
    }
    leave(o)
}
pub unsafe fn register(hwnd: H) -> bool {
    let vt = Box::leak(Box::new([
        query as *const () as H,
        count as *const () as H,
        count as *const () as H,
        enter as *const () as H,
        over as *const () as H,
        leave as *const () as H,
        drop_files as *const () as H,
    ]));
    let o = Box::leak(Box::new(Object {
        vt: vt.as_ptr(),
        hwnd,
        id: TARGET,
        accept: false,
    }));
    RegisterDragDrop(hwnd, o as *mut _ as H) >= 0
}
extern "system" fn cont(_: H, esc: i32, key: u32) -> i32 {
    if esc != 0 {
        0x40101
    } else if key & 1 == 0 {
        0x40100
    } else {
        0
    }
}
extern "system" fn feedback(_: H, _: u32) -> i32 {
    0x40102
}

#[link(name = "shell32")]
extern "system" {
    fn SHBindToParent(full: H, iid: &Guid, folder: &mut H, child: &mut H) -> i32;
}
// Let Explorer create the file data object, including CF_HDROP.
pub unsafe fn shell_data(s: &str) -> Option<H> {
    let mut pid = 0;
    if SHParseDisplayName(w(s).as_ptr(), 0, &mut pid, 0, 0) < 0 {
        return None;
    }
    let mut obj = 0;
    let mut parent = 0;
    let mut child = 0;
    let folder = guid(0x000214e6_0000_0000_c000_000000000046);
    if SHBindToParent(pid, &folder, &mut parent, &mut child) >= 0 {
        slot::<extern "system" fn(H, H, u32, &H, &Guid, H, &mut H) -> i32>(parent, 10)(
            parent, 0, 1, &child, &DATA, 0, &mut obj,
        );
        release(parent);
    }
    CoTaskMemFree(pid);
    (obj != 0).then_some(obj)
}
pub unsafe fn drag(s: &str) -> bool {
    let Some(obj) = shell_data(s) else {
        return false;
    };
    let v = [
        query as *const () as H,
        count as *const () as H,
        count as *const () as H,
        cont as *const () as H,
        feedback as *const () as H,
    ];
    let source = Object {
        vt: v.as_ptr(),
        hwnd: 0,
        id: SOURCE,
        accept: false,
    };
    let mut effect = 0;
    let hr = DoDragDrop(obj, &source as *const _ as H, 1, &mut effect);
    release(obj);
    hr >= 0
}

#[cfg(test)]
pub unsafe fn check_data(obj: H, path: &std::path::Path) -> bool {
    let mut o = Object {
        vt: std::ptr::null(),
        hwnd: 0,
        id: TARGET,
        accept: false,
    };
    let mut e = 1;
    enter(&mut o, obj, 0, 0, &mut e);
    if e == 0 {
        eprintln!("CF_HDROP unavailable");
        return false;
    }
    drop_files(&o, obj, 0, 0, &mut e);
    eprintln!(
        "Drop effect {e}, file match {:?}",
        super::DROPPED.with(|q| q.borrow().clone())
    );
    e == 1 && super::DROPPED.with(|q| q.borrow().first().is_some_and(|p| p == path))
}
