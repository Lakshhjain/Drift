#![cfg_attr(not(test), windows_subsystem = "windows")]
#![allow(non_snake_case, dead_code, unused_imports)]
mod bluetooth;
mod data;
mod drop;
mod media;
mod paint;
mod ui;
mod win;
use data::*;
use media::*;
use paint::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    sync::mpsc::*,
};
use win::*;
#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Act {
    #[default]
    None,
    Tab(usize),
    Pin,
    Close,
    Toggle,
    Prev,
    Next,
    Seek,
    Month(i32),
    SelectDate(i32),
    Today,
    Switch(usize),
    Dock(usize),
    BtRefresh,
    BtSettings,
    Minutes(i32),
    Preset(u64),
    Start,
    Reset,
    Week(bool),
    Alert(usize),
    Add,
    File(usize),
    Reveal(usize),
    Remove(usize),
    Setting(usize),
    Quit,
    Folder,
    Scroll(i32),
    Color(usize),
    Visibility(usize),
    Clear,
}
#[derive(Default)]
struct App {
    height_now: f32,
    height_target: f32,
    height_from: f32,
    resize_tick: u64,
    tab: usize,
    pinned: bool,
    expanded: bool,
    dragging: bool,
    hover: Act,
    hits: Vec<(Act, f32, f32, f32, f32)>,
    press: Act,
    at: Point,
    offset: usize,
    month: i32,
    selected: i32,
    quick: Vec<(String, u64)>,
    ranked_at: u64,
    dock: Dock,
    work: Rect,
    origin: Point,
    drag_start: Point,
    moving: bool,
    passing: bool,
    week: bool,
    settings: [bool; 6],
    color: usize,
    dir: PathBuf,
    files: Vec<PathBuf>,
    stats: Stats,
    alerts: BTreeSet<String>,
    fired: BTreeSet<String>,
    rows: Vec<(String, u64)>,
    timer: Timer,
    media: Media,
    toast: String,
    toast_until: u64,
    keep: u64,
    started: u64,
    from: f32,
    target: f32,
    progress: f32,
    changed: u64,
    hidden: bool,
    dirty: bool,
    blocked: bool,
    icon: H,
    hwnd: H,
    full: bool,
    anim_at: u64,
    close_time: u64,
    scale: f32,
    mx: f32,
    my: f32,
    painted: u64,
    laststat: u64,
    hotkey: bool,
    visibility: usize,
    edge_since: Option<u64>,
    bt: bluetooth::Snapshot,
    bt_rx: Option<Receiver<bluetooth::Snapshot>>,
    bt_checked: u64,
    bt_due: u64,
    edge_latched: bool,
    explicit_reveal: bool,
    confirm: u64,
}
fn ms() -> u64 {
    unsafe { GetTickCount64() }
}
// Proportional offsets within the usable desktop. Keeping the same fraction as
// the panel grows lets each edge open inward and keeps the strip within reach.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dock(u32, u32);
const EDGES: [Dock; 4] = [
    Dock(5000, 0),
    Dock(0, 5000),
    Dock(10000, 5000),
    Dock(5000, 10000),
];
impl Default for Dock {
    fn default() -> Self {
        EDGES[0]
    }
}
impl Dock {
    fn position(self, r: Rect, w: i32, h: i32) -> Point {
        let place = |n: i32, q: u32| (n.max(0) as i64 * q.min(10000) as i64 / 10000) as i32;
        Point {
            x: r.l + place(r.r - r.l - w, self.0),
            y: r.t + place(r.b - r.t - h, self.1),
        }
    }
    fn from_drag(r: Rect, w: i32, h: i32, x: i32, y: i32) -> Self {
        let fraction = |offset: i32, len: i32| {
            ((offset as i64 * 10000 + len.max(1) as i64 / 2) / len.max(1) as i64).clamp(0, 10000)
                as u32
        };
        Self(
            fraction(x - r.l, r.r - r.l - w),
            fraction(y - r.t, r.b - r.t - h),
        )
    }
}
impl App {
    fn init(dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&dir);
        let mut a = App {
            stats: stats(&dir),
            files: load(&dir, "shelf.txt").lines().map(PathBuf::from).collect(),
            alerts: load(&dir, "alerts.txt").lines().map(String::from).collect(),
            dir,
            work: unsafe { work_area() },
            ..Default::default()
        };
        let prefs = load(&a.dir, "settings.txt");
        let n: Vec<u64> = prefs
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .collect();
        a.settings = [true, false, true, true, false, false];
        if n.len() >= 9 {
            for i in 0..6 {
                a.settings[i] = n[i] > 0
            }
            a.color = n[6].min(2) as usize;
            a.timer.minutes = n[8].clamp(1, 180);
        } else {
            a.timer.minutes = 25
        }
        a.visibility = n.get(9).copied().unwrap_or(1).min(3) as usize;
        if n.len() >= 12 {
            a.dock = Dock(n[10].min(10000) as u32, n[11].min(10000) as u32);
        }
        a.today();
        a.laststat = ms();
        a
    }
    fn store(&self) {
        let mut p = self
            .settings
            .iter()
            .map(|&b| format!("{} ", b as u8))
            .collect::<String>();
        p += &format!(
            "{} 0 {} {} {} {}",
            self.color, self.timer.minutes, self.visibility, self.dock.0, self.dock.1
        );
        save(&self.dir, "settings.txt", &p);
        save(
            &self.dir,
            "shelf.txt",
            &self
                .files
                .iter()
                .map(|s| s.to_string_lossy())
                .collect::<Vec<_>>()
                .join("\n"),
        );
        save(
            &self.dir,
            "alerts.txt",
            &self.alerts.iter().cloned().collect::<Vec<_>>().join("\n"),
        );
        store_stats(&self.dir, &self.stats);
    }
    fn today(&mut self) {
        let (y, m, d) = local_date();
        self.month = month_index(y, m);
        self.selected = d;
    }
    fn strip(&self) -> Rect {
        let w = ((self.size().0 + 2.) * self.scale).ceil() as i32;
        let h = (38. * self.scale).ceil() as i32;
        let p = self.dock.position(self.work, w, h);
        Rect {
            l: p.x,
            t: p.y,
            r: p.x + w,
            b: p.y + (33. * self.scale).ceil() as i32,
        }
    }
    fn pointer(&mut self, pt: Point) {
        self.mx = (pt.x - self.origin.x) as f32 / self.scale - 1.;
        self.my = (pt.y - self.origin.y) as f32 / self.scale;
    }
    fn ghost(&self) -> bool {
        self.visibility == 3 && !self.expanded
    }
    fn move_panel(&mut self, pt: Point) {
        let dx = pt.x - self.at.x;
        let dy = pt.y - self.at.y;
        if !self.moving && dx.abs() + dy.abs() < 5 {
            return;
        }
        self.moving = true;
        let w = (430. * self.scale).ceil() as i32;
        let h = ((self.size().1 + 6.) * self.scale).ceil() as i32;
        self.dock = Dock::from_drag(
            self.work,
            w,
            h,
            self.drag_start.x + dx,
            self.drag_start.y + dy,
        );
        self.dirty = true;
    }
    fn hint(&mut self, s: &str) {
        self.toast = s.into();
        self.toast_until = ms() + 2200;
        self.keep = self.toast_until;
        self.dirty = true
    }
    fn expand(&mut self, v: bool) {
        if self.expanded == v {
            return;
        }
        self.from = self.progress;
        self.target = if v { 1. } else { 0. };
        self.started = ms();
        self.expanded = v;
        if v && self.tab == 5 {
            self.bt_due = 0;
        }
        if !v {
            self.explicit_reveal = false;
            self.edge_since = None;
        }
        if v && self.tab == 6 {
            self.today();
        }
        if v && self.tab == 5 {
            self.bt.devices.clear();
            self.bt_checked = 0;
            self.offset = 0;
        }
        self.dirty = true;
        if !v {
            self.hover = Act::None;
            self.press = Act::None;
            self.dragging = false;
            self.pinned = false;
            self.keep = 0;
            self.blocked = true
        }
    }
    fn tab(&mut self, t: usize) {
        self.tab = t;
        if t == 5 {
            self.bt_due = 0;
            self.bt.devices.clear();
            self.bt_checked = 0;
        }
        if t == 6 {
            self.today();
        }
        self.offset = 0;
        self.changed = ms();
        self.toast_until = 0;
        self.dirty = true
    }
    fn reveal_from_tray(&mut self, settings: bool) {
        if self.expanded && !settings {
            self.expand(false);
            return;
        }
        self.show();
        self.pinned = false;
        if settings {
            self.tab(4);
        }
    }
    fn show(&mut self) {
        self.blocked = false;
        self.expand(true);
        self.keep = ms() + 2200;
        self.dirty = true
    }
    fn bt_tick(&mut self, t: u64) {
        if let Some(rx) = &self.bt_rx {
            match rx.try_recv() {
                Ok(snapshot) => {
                    self.bt = snapshot;
                    if self.tab == 5 {
                        self.offset = self.offset.min(self.bt.devices.len().saturating_sub(4));
                    }
                    self.bt_checked = now();
                    self.bt_due = t + 15000;
                    self.bt_rx = None;
                    self.dirty = true;
                }
                Err(TryRecvError::Disconnected) => {
                    self.bt.devices.clear();
                    self.bt.failed = true;
                    self.bt_due = t + 15000;
                    self.bt_rx = None;
                    self.dirty = true;
                }
                Err(TryRecvError::Empty) => {}
            }
        }
        if self.tab == 5
            && self.expanded
            && !self.hidden
            && self.bt_rx.is_none()
            && t >= self.bt_due
        {
            let (tx, rx) = channel();
            self.bt_rx = Some(rx);
            self.dirty = true;
            std::thread::spawn(move || {
                let _ = tx.send(bluetooth::read());
            });
        }
    }
    // The gesture uses logical pixels on the same display as the centered window.
    fn ctrl_zone(dx: f32, y: f32, ctrl: bool) -> bool {
        ctrl && dx.abs() <= 120. && (0.0..=32.).contains(&y)
    }
    // 0 = normal strip, 1 = hide on overlap, 2 = tray only, 3 = click-through.
    fn should_hide(&mut self, covered: bool, edge: bool, pressed: bool, t: u64) -> bool {
        let fullscreen = self.settings[2] && self.full;
        let smart = self.visibility == 1 && covered;
        let auto = self.visibility == 2 || smart;
        if !edge {
            self.edge_latched = false;
        }
        if pressed && edge {
            self.edge_latched = true;
        }
        // A deliberate Ctrl gesture is independent of the ordinary hover setting.
        // Require leaving the area or releasing Ctrl after dismissal or a click.
        let allow_edge = matches!(self.visibility, 1 | 3)
            && !self.expanded
            && edge
            && !pressed
            && !self.edge_latched;
        if allow_edge {
            let since = *self.edge_since.get_or_insert(t);
            if t.saturating_sub(since) >= 120 {
                self.edge_latched = true;
                self.blocked = false;
                self.explicit_reveal = true;
                self.expand(true);
                self.keep = t + 550;
                self.close_time = 0;
                self.edge_since = None;
            }
        } else {
            self.edge_since = None;
            if self.expanded && edge {
                self.edge_latched = true;
            }
        }
        if self.explicit_reveal && self.expanded {
            return false;
        }
        if self.pinned || self.dragging || t < self.keep {
            return false;
        }
        if fullscreen {
            return true;
        }
        auto && !self.expanded && self.progress <= 0.
    }
    fn add_files(&mut self, files: Vec<PathBuf>) {
        for f in files.into_iter().rev() {
            if f.is_absolute() {
                self.files.retain(|e| *e != f);
                self.files.insert(0, f)
            }
        }
        self.files.truncate(200);
        self.dragging = false;
        self.show();
        self.tab(3);
        self.store()
    }
    fn hit(&self, x: f32, y: f32) -> Act {
        self.hits
            .iter()
            .rev()
            .find(|(_, l, t, w, h)| x >= *l && y >= *t && x < *l + *w && y < *t + *h)
            .map(|v| v.0)
            .unwrap_or_default()
    }
    fn scroll(&mut self, d: i32) {
        let n = match self.tab {
            2 => self.rows.len(),
            3 => self.files.len(),
            5 => self.bt.devices.len(),
            _ => 0,
        };
        self.offset = (self.offset as i32 + d).clamp(0, n.saturating_sub(4) as i32) as usize;
        self.dirty = true
    }
    fn report(&mut self, title: &str, msg: &str) {
        unsafe {
            tray(self.hwnd, self.icon, 1, title, msg);
            if self.settings[3] {
                MessageBeep(0x40);
            }
        }
    }
    fn record(&mut self) {
        let (name, full) = unsafe { foreground(self.settings[1]) };
        if self.full != full {
            self.full = full;
            self.dirty = true
        }
        let t = ms();
        let dt = (t - self.laststat) / 1000;
        self.laststat += dt * 1000;
        if self.settings[1] && !name.is_empty() && dt > 0 && dt <= 6 {
            let date = day(now());
            let n = self.stats.entry((date.clone(), name.clone())).or_default();
            *n += dt;
            self.ranked_at = 0;
            if *n >= 1800
                && self.alerts.contains(&name)
                && self.fired.insert(format!("{}{}", date, name))
            {
                self.report("Time check", &format!("30 minutes in {} today", name));
            }
        }
    }
    fn act(&mut self, ac: Act, tx: &Sender<Cmd>) -> bool {
        use Act::*;
        self.dirty = true;
        match ac {
            Tab(t) => self.tab(t),
            Pin => self.pinned = !self.pinned,
            Close => self.expand(false),
            Toggle | Prev | Next | Seek => {
                if !self.media.connected {
                    let cmd = match ac {
                        Prev => 12,
                        Next => 11,
                        _ => 14,
                    };
                    unsafe {
                        PostMessageW(self.hwnd, 0x319, self.hwnd, cmd << 16);
                    }
                    self.hint("Sent to Windows media controls")
                } else {
                    let cmd = match ac {
                        Prev => Cmd::Previous,
                        Next => Cmd::Next,
                        Seek => Cmd::Seek(
                            (((self.mx - 65.) / 298.).clamp(0., 1.) * self.media.end as f32) as i64,
                        ),
                        _ => Cmd::Toggle,
                    };
                    let _ = tx.send(cmd);
                }
            }
            Today => self.today(),
            SelectDate(d) => self.selected = d,
            Month(delta) => {
                self.month = (self.month + delta).clamp(12, 119999);
                self.selected = self
                    .selected
                    .min(month_days(self.month / 12, self.month % 12 + 1));
            }
            Dock(i) => {
                self.dock = EDGES[i];
                self.keep = ms() + 1850;
            }
            Switch(i) => {
                if let Some((name, _)) = self.quick.get(i) {
                    if unsafe { switch_to(name) } {
                        self.expand(false)
                    } else {
                        self.hint("No available window for this app")
                    }
                }
            }
            BtRefresh => {
                self.bt_due = 0;
            }
            BtSettings => {
                if !open("ms-settings:bluetooth") {
                    self.hint("Windows Bluetooth settings unavailable")
                } else {
                    self.expand(false)
                }
            }
            Minutes(d) => {
                self.timer.reset();
                self.timer.minutes = (self.timer.minutes as i32 + d).clamp(1, 180) as u64
            }
            Preset(t) => {
                self.timer.reset();
                self.timer.minutes = t
            }
            Start => self.timer.toggle(now()),
            Reset => self.timer.reset(),
            Week(b) => {
                self.week = b;
                self.offset = 0
            }
            Alert(j) => {
                if let Some((name, _)) = self.rows.get(j) {
                    if !self.alerts.remove(name) {
                        self.alerts.insert(name.clone());
                        self.hint("Alert set for 30 minutes of use today")
                    } else {
                        self.hint("App alert off")
                    }
                }
            }
            Add => {
                if let Some(f) = unsafe { choose(self.hwnd) } {
                    self.add_files(f)
                }
            }
            File(j) | Reveal(j) => {
                if let Some(p) = self.files.get(j) {
                    if !p.exists() {
                        self.hint("This item moved or is unavailable")
                    } else if !reveal(&p.to_string_lossy()) {
                        self.hint("Explorer could not locate this item")
                    }
                }
            }
            Remove(j) => {
                if j < self.files.len() {
                    self.files.remove(j);
                    self.scroll(0)
                }
            }
            Setting(j) => {
                self.settings[j] = !self.settings[j];
                if j == 1 {
                    self.ranked_at = 0;
                    self.laststat = ms()
                }
            }
            Quit => return false,
            Folder => {
                open(&self.dir.to_string_lossy());
            }
            Scroll(i) => self.scroll(i),
            Color(j) => self.color = j,
            Visibility(j) => {
                self.visibility = j;
                self.edge_since = std::option::Option::None;
                self.pinned = false;
                self.keep = 0;
                if j == 2 {
                    self.expand(false);
                }
            }
            Clear => {
                if self.confirm > ms() {
                    self.stats.clear();
                    self.quick.clear();
                    self.ranked_at = 0;
                    self.alerts.clear();
                    self.fired.clear();
                    self.confirm = 0;
                    self.hint("Activity history cleared")
                } else {
                    self.confirm = ms() + 3200;
                    self.hint("Click Clear again to erase activity history")
                }
            }
            None => {}
        }
        if matches!(
            ac,
            Setting(_)
                | Dock(_)
                | Preset(_)
                | Minutes(_)
                | Remove(_)
                | Alert(_)
                | Color(_)
                | Visibility(_)
                | Clear
        ) {
            self.store()
        }
        true
    }
}
#[repr(C)]
struct Picker {
    size: u32,
    owner: H,
    instance: H,
    filter: H,
    custom: H,
    maxcustom: u32,
    index: u32,
    files: H,
    max: u32,
    titlebuf: H,
    titlelen: u32,
    folder: H,
    title: H,
    flags: u32,
    offset: u16,
    ext: u16,
    def: H,
    data: H,
    hook: H,
    template: H,
    res: H,
    n: u32,
    ex: u32,
}
#[link(name = "comdlg32")]
extern "system" {
    fn GetOpenFileNameW(p: &mut Picker) -> i32;
}
unsafe fn choose(h: H) -> Option<Vec<PathBuf>> {
    let mut p: Picker = std::mem::zeroed();
    p.size = std::mem::size_of::<Picker>() as u32;
    p.owner = h;
    let mut data = vec![0u16; 65536];
    p.files = data.as_mut_ptr() as H;
    p.max = 65536;
    p.flags = 0x80000 | 0x200 | 0x1000 | 8 | 4;
    let title = w("Add files to Drift");
    p.title = title.as_ptr() as H;
    if GetOpenFileNameW(&mut p) == 0 {
        return None;
    }
    let mut names = data
        .split(|v| *v == 0)
        .take_while(|v| !v.is_empty())
        .map(|v| PathBuf::from(String::from_utf16_lossy(v)));
    let first = names.next()?;
    let mut files: Vec<_> = names.map(|e| first.join(e)).collect();
    if files.is_empty() {
        files.push(first)
    }
    Some(files)
}

use std::cell::RefCell;
thread_local! {static DROPPED:RefCell<Vec<PathBuf>>=RefCell::new(Vec::new());static RUN:RefCell<Option<Runtime>>=RefCell::new(None);}
struct Runtime {
    a: App,
    p: Paint,
    tx: Sender<Cmd>,
    rx: Receiver<(Media, bool)>,
    second: u64,
    save_at: u64,
    interval: u32,
    taskbar: u32,
    timeout: u64,
    trace: bool,
}
impl Runtime {
    unsafe fn tick(&mut self) {
        let a = &mut self.a;
        let t = ms();
        let s = now();
        a.bt_tick(t);
        if self.timeout != 0 && t > self.timeout {
            PostMessageW(a.hwnd, 16, 0, 0);
            return;
        }
        if self.second != s {
            self.second = s;
            if a.timer.tick(s) {
                a.report(
                    "Focus complete",
                    "Your focus session is over. Take a break.",
                );
                if !a.hidden {
                    a.tab(1);
                    a.show()
                }
            }
            if t - a.laststat >= 1900 {
                a.record()
            }
            if s >= self.save_at {
                if a.settings[1] {
                    store_stats(&a.dir, &a.stats)
                }
                self.save_at = s + 30
            }
            if a.timer.end > 0
                || a.expanded && (a.tab == 2 || a.tab == 0 && a.settings[1] && s % 2 == 0)
                || s % 60 == 0
            {
                a.dirty = true
            }
        }
        while let Ok((m, failed)) = self.rx.try_recv() {
            if !std::sync::Arc::ptr_eq(&m.cover, &a.media.cover) {
                self.p.set_image(&m.cover)
            }
            a.media = m;
            if failed {
                a.hint("The player did not accept that command")
            }
            a.dirty = true
        }
        if a.toast_until != 0 && t >= a.toast_until {
            a.toast_until = 0;
            a.dirty = true
        }
        let mut pos = Point::default();
        GetCursorPos(&mut pos);
        let sc = a.scale;
        let (small, h) = a.size();
        if a.height_target != h {
            a.height_target = h;
            a.height_from = a.height_now;
            a.resize_tick = t;
        }
        if a.height_now != h {
            let u = (t.saturating_sub(a.resize_tick) as f32 / 165.).min(1.);
            a.height_now = if !a.expanded
                || a.progress != 1.
                || a.settings[4]
                || u >= 1.
                || a.height_from == 0.
            {
                h
            } else {
                h + (a.height_from - h) * (1. - u).powi(3)
            };
            a.dirty = true;
        }
        if a.press == Act::Close {
            if GetAsyncKeyState(1) < 0 {
                a.move_panel(pos);
            } else if a.moving {
                a.moving = false;
                a.press = Act::None;
                a.store();
                ReleaseCapture();
            }
        }
        let strip = a.strip();
        let dx = (pos.x - (strip.l + strip.r) / 2) as f32 / sc;
        let dy = (pos.y - strip.t) as f32 / sc;
        a.pointer(pos);
        let in_pill = dx.abs() <= small / 2. && (0.0..=33.).contains(&dy);
        let inside = a.mx >= -2. && a.mx < 430. && a.my >= -1. && a.my < h + 3.;
        if !in_pill {
            a.blocked = false
        }
        let covered = a.visibility == 1 && strip_covered(strip);
        let hide = a.should_hide(
            covered,
            App::ctrl_zone(
                dx,
                dy,
                GetAsyncKeyState(0x11) < 0
                    || GetAsyncKeyState(0xa2) < 0
                    || GetAsyncKeyState(0xa3) < 0,
            ),
            GetAsyncKeyState(1) < 0 || GetAsyncKeyState(2) < 0,
            t,
        );
        if hide != a.hidden {
            a.hidden = hide;
            if hide {
                ShowWindow(a.hwnd, 0);
            } else {
                a.dirty = true;
                ShowWindow(a.hwnd, 8);
                SetWindowPos(a.hwnd, usize::MAX, 0, 0, 0, 0, 0x13);
            }
        }
        if !hide
            && a.visibility < 2
            && !covered
            && !a.expanded
            && a.settings[0]
            && in_pill
            && !a.blocked
            && a.progress == 0.
        {
            a.expand(true)
        }
        if a.expanded && !inside && !a.pinned && !a.dragging && t >= a.keep && a.press == Act::None
        {
            if a.close_time == 0 {
                a.close_time = t + 320
            } else if t >= a.close_time {
                a.expand(false)
            }
        } else {
            a.close_time = 0
        }
        if a.expanded && GetAsyncKeyState(27) < 0 && !a.dragging {
            if a.press == Act::Close {
                ReleaseCapture();
                a.moving = false;
                a.store();
            }
            a.expand(false)
        }
        if a.press != Act::None && GetAsyncKeyState(1) >= 0 && t.saturating_sub(a.anim_at) > 900 {
            a.press = Act::None;
            a.dirty = true
        }
        if a.progress != a.target {
            let v = if a.settings[4] {
                1.
            } else {
                ((t.saturating_sub(a.started)) as f32 / if a.expanded { 245. } else { 190. })
                    .min(1.)
            };
            let ease = 1. - (1. - v).powi(4);
            a.progress = if v == 1. {
                a.target
            } else {
                a.from + (a.target - a.from) * ease
            };
            a.dirty = true
        }
        if a.expanded && t.saturating_sub(a.changed) < 180 {
            a.dirty = true
        }
        if a.progress > 0.98 {
            let over = a.hit(a.mx, a.my);
            if over != a.hover {
                a.hover = over;
                a.dirty = true
            }
        }
        if !a.hidden && !a.expanded && a.media.playing && !a.settings[4] && t - a.painted >= 42 {
            a.dirty = true
        }
        if a.passing != a.ghost() {
            a.passing = a.ghost();
            let old = GetWindowLongW(a.hwnd, -20);
            SetWindowLongW(
                a.hwnd,
                -20,
                if a.passing { old | 0x20 } else { old & !0x20 },
            );
            a.dirty = true;
        }
        if a.dirty && !hide {
            let (w, h) = a.render(&mut self.p);
            a.origin = a.dock.position(a.work, w, h);
            let ok = UpdateLayeredWindow(
                a.hwnd,
                0,
                &a.origin,
                &Point { x: w, y: h },
                self.p.dc,
                &Point::default(),
                0,
                &[0, 0, if a.ghost() { 86 } else { 255 }, 1],
                2,
            );
            if self.trace && (a.painted == 0 || a.progress == 1. && a.expanded) {
                let _ = fs::write(
                    "work/window.txt",
                    format!(
                        "UpdateLayeredWindow={} {}x{}  hotkey={}  scale={}",
                        ok, w, h, a.hotkey, sc
                    ),
                );
            }
            if self.trace && a.bt_checked > 0 {
                let _ = fs::write(
                    "work/battery-test.txt",
                    format!(
                        "tab={} devices={} live={} readings={} failed={}",
                        a.tab,
                        a.bt.devices.len(),
                        a.bt.devices.iter().filter(|d| d.connected).count(),
                        a.bt.devices.iter().filter(|d| d.percent.is_some()).count(),
                        a.bt.failed
                    ),
                );
            }
            a.painted = t;
            a.dirty = false
        }
        let interval = if a.height_now != h
            || a.progress != a.target
            || t.saturating_sub(a.changed) < 180
            || a.press != Act::None
        {
            15
        } else if matches!(a.visibility, 1 | 3) && !a.expanded {
            if a.edge_since.is_some() {
                16
            } else {
                40
            }
        } else if a.expanded || a.media.playing && !a.settings[4] {
            48
        } else {
            450
        };
        if interval != self.interval {
            SetTimer(a.hwnd, 1, interval, 0);
            self.interval = interval
        }
    }
    unsafe fn handle(&mut self, h: H, m: u32, x: H, y: isize) -> Option<isize> {
        let a = &mut self.a;
        if m == self.taskbar {
            tray(h, a.icon, 0, "", "");
            return Some(0);
        }
        match m {
            0x215 if a.press == Act::Close => {
                a.press = Act::None;
                if a.moving {
                    a.store();
                }
                a.moving = false;
                a.dirty = true;
            }
            0x113 => {}
            0x219 => {
                a.bt_due = ms() + 650;
            }
            0x1a | 0x7e | 0x2e0 => {
                a.work = work_area();
                let sc = dpi();
                if sc != a.scale {
                    a.scale = sc;
                    self.p = Paint::new(sc);
                    self.p.set_image(&a.media.cover)
                }
                a.dirty = true
            }
            0x8001 | 0x312 => {
                if m == 0x312 || y == 0x202 {
                    a.reveal_from_tray(false)
                } else if y == 0x205 {
                    a.reveal_from_tray(true)
                }
            }
            0x8002 => {
                a.dragging = x == 1;
                if a.dragging {
                    a.show();
                    a.tab(3)
                } else {
                    a.dirty = true
                }
            }
            0x8003 => {
                let files = DROPPED.with(|v| std::mem::take(&mut *v.borrow_mut()));
                if !files.is_empty() {
                    a.add_files(files)
                }
            }
            0x233 => {
                a.add_files(drop::paths(x));
                DragFinish(x)
            }
            0x205 => {
                a.show();
                a.tab(4)
            }
            0x20 => {
                SetCursor(LoadCursorW(
                    0,
                    if !a.expanded || a.hover != Act::None {
                        32649
                    } else {
                        32512
                    },
                ));
                return Some(1);
            }
            0x200 | 0x201 | 0x202 | 0x20a => {
                let mut pt = Point::default();
                GetCursorPos(&mut pt);
                a.pointer(pt);
                let ac = a.hit(a.mx, a.my);
                if m == 0x201 {
                    a.at = pt;
                    a.anim_at = ms();
                    if !a.expanded {
                        a.show()
                    } else if a.progress > 0.92 {
                        a.press = ac;
                        if ac == Act::Close {
                            a.drag_start = a.origin;
                            a.moving = false;
                            SetCapture(h);
                        }
                        a.dirty = true
                    }
                } else if m == 0x202 {
                    let prev = a.press;
                    a.press = Act::None;
                    a.dirty = true;
                    if prev == Act::Close {
                        a.move_panel(pt);
                        ReleaseCapture();
                        if a.moving {
                            a.moving = false;
                            a.store();
                            a.keep = ms() + 550;
                            self.tick();
                            return Some(0);
                        }
                    }
                    if prev != Act::None && (prev == ac || prev == Act::Seek) {
                        if !a.act(prev, &self.tx) {
                            PostMessageW(h, 16, 0, 0);
                            return Some(0);
                        }
                    }
                } else if m == 0x20a {
                    a.scroll(if (x >> 16) as i16 > 0 { -1 } else { 1 })
                } else {
                    if x & 1 == 0 && a.press != Act::Close {
                        a.press = Act::None
                    }
                    if let Act::File(i) = a.press {
                        if (a.at.x - pt.x).abs() + (a.at.y - pt.y).abs() > 5 {
                            a.press = Act::None;
                            if let Some(f) = a.files.get(i) {
                                if !drop::drag(&f.to_string_lossy()) {
                                    a.hint("File unavailable for dragging")
                                }
                            }
                        }
                    }
                    if a.press == Act::Close {
                        a.move_panel(pt);
                    }
                    if a.press == Act::Seek {
                        a.dirty = true
                    }
                    if !a.expanded
                        && a.settings[0]
                        && !a.blocked
                        && a.visibility < 2
                        && (a.visibility == 0 || !strip_covered(a.strip()))
                    {
                        a.expand(true)
                    }
                    if a.progress == a.target && a.hover == ac && !a.dirty {
                        return Some(0);
                    }
                }
            }
            16 => {
                a.store();
                tray(h, a.icon, 2, "", "");
                RevokeDragDrop(h);
                PostQuitMessage(0);
                return Some(0);
            }
            0x11 => {
                a.store();
                return Some(1);
            }
            _ => return None,
        }
        self.tick();
        Some(0)
    }
}
unsafe extern "system" fn wnd(h: H, m: u32, x: H, y: isize) -> isize {
    let r = RUN.with(|ctx| {
        ctx.try_borrow_mut()
            .ok()
            .and_then(|mut a| a.as_mut().and_then(|r| r.handle(h, m, x, y)))
    });
    r.unwrap_or_else(|| DefWindowProcW(h, m, x, y))
}
unsafe fn dpi() -> f32 {
    let r = work_area();
    (GetDpiForSystem() as f32 / 96.)
        .min((r.r - r.l) as f32 / 460.)
        .min((r.b - r.t) as f32 / 444.)
        .clamp(0.7, 4.)
}
unsafe fn make_icon() -> H {
    let mut colors = [0u32; 32 * 32];
    for (i, n) in [7, 15, 25, 12, 18, 8].iter().enumerate() {
        for y in 16 - n / 2..=16 + n / 2 {
            for x in 0..3 {
                colors[y * 32 + 2 + i * 5 + x] = 0xff89dafa;
            }
        }
    }
    CreateIcon(
        0,
        32,
        32,
        1,
        32,
        [255u8; 128].as_ptr(),
        colors.as_ptr() as *const u8,
    )
}
fn main() {
    unsafe {
        SetProcessDpiAwarenessContext(-4);
        OleInitialize(0);
        let args: Vec<_> = std::env::args().collect();
        let test = args.iter().any(|v| v == "--check");
        let preview = args.iter().any(|v| v == "--preview");
        let dir = if test || preview {
            PathBuf::from("work/testdata")
        } else {
            PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_else(|| ".".into()))
                .join("DriftNotch")
        };
        let mut a = App::init(dir);
        a.scale = dpi();
        if preview {
            preview_all(a);
            return;
        }
        let name = w(if test { "DriftCheck" } else { "DriftNotch" });
        let old = FindWindowW(name.as_ptr(), 0);
        if old != 0 {
            PostMessageW(old, 0x8001, 0, 0x202);
            return;
        }
        let instance = GetModuleHandleW(0);
        a.icon = make_icon();
        let wc = Class {
            style: 0,
            proc: wnd,
            extra: 0,
            extra2: 0,
            module: instance,
            icon: a.icon,
            cursor: LoadCursorW(0, 32512),
            bg: 0,
            menu: 0,
            name: name.as_ptr(),
        };
        assert_ne!(RegisterClassW(&wc), 0);
        let h = CreateWindowExW(
            0x08080088,
            name.as_ptr(),
            w("Drift 1.4").as_ptr(),
            0x80000000,
            0,
            0,
            1,
            1,
            0,
            0,
            instance,
            0,
        );
        assert_ne!(h, 0);
        a.hwnd = h;
        a.hotkey = RegisterHotKey(h, 1, 0x4003, 78) != 0;
        let ole = drop::register(h);
        if !ole {
            DragAcceptFiles(h, 1)
        }
        let (tx, rx) = media::worker();
        let p = Paint::new(a.scale);
        a.dirty = true;
        if !test && !a.dir.join("settings.txt").exists() {
            a.show();
            a.tab(4);
        }
        if test || args.iter().any(|v| v == "--open") {
            a.show();
            a.pinned = true;
            a.tab(if test { 5 } else { 1 });
        }
        let taskbar = RegisterWindowMessageW(w("TaskbarCreated").as_ptr());
        tray(h, a.icon, 0, "", "");
        let mut rt = Runtime {
            a,
            p,
            tx,
            rx,
            second: 0,
            save_at: now() + 30,
            interval: 0,
            taskbar,
            timeout: if test { ms() + 12500 } else { 0 },
            trace: test,
        };
        rt.tick();
        if test {
            // Compare actual Windows hit tests on exactly the same pixel of our own window.
            ShowWindow(h, 8);
            rt.a.settings[2] = false;
            rt.a.settings[0] = false;
            rt.a.settings[4] = true;
            rt.a.dock = EDGES[2];
            rt.a.expand(false);
            rt.a.visibility = 0;
            rt.a.dirty = true;
            rt.tick();
            let r = rt.a.strip();
            let point = Point {
                x: (r.l + r.r) / 2,
                y: (r.t + r.b) / 2,
            };
            let regular = WindowFromPoint(point) == h;
            rt.a.visibility = 3;
            rt.tick();
            let transparent = GetWindowLongW(h, -20) & 0x20 != 0 && WindowFromPoint(point) != h;
            rt.a.show();
            rt.a.pinned = true;
            rt.tick();
            let restored = GetWindowLongW(h, -20) & 0x20 == 0 && WindowFromPoint(point) == h;
            let _ = fs::write(
                "work/ghost-test.txt",
                format!(
                    "regular={regular} passes_through={transparent} interactive_again={restored}"
                ),
            );
            rt.a.dock = EDGES[0];
            rt.a.dirty = true;
            rt.tick();
        }
        RUN.with(|v| *v.borrow_mut() = Some(rt));
        if RUN.with(|v| !v.borrow().as_ref().unwrap().a.hidden) {
            ShowWindow(h, 8);
        }
        SetWindowPos(h, usize::MAX, 0, 0, 0, 0, 0x13);
        let mut msg = [0u64; 8];
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            DispatchMessageW(&msg);
        }
        RUN.with(|v| *v.borrow_mut() = None);
        DestroyWindow(h);
        OleUninitialize();
    }
}
fn preview_all(mut a: App) {
    let mut p = unsafe { Paint::new(1.) };
    a.stats.clear();
    a.hotkey = false;
    a.settings[1] = true;
    a.changed = 0;
    a.files = vec![
        PathBuf::from(r"C:\Projects\UART\simulation.vcd"),
        PathBuf::from(r"C:\Notes\Digital Communication.pdf"),
    ];
    a.stats.insert((day(now()), "Code".into()), 2512);
    a.stats.insert((day(now()), "Folio".into()), 3600);
    a.stats.insert((day(now()), "brave".into()), 1550);
    a.stats.insert((day(now()), "explorer".into()), 461);
    a.stats.insert((day(now() - 86400), "Code".into()), 1800);
    for i in 0..12 {
        a.tab = i.min(4);
        a.progress = 1.;
        if i == 5 {
            a.tab = 6;
            a.today();
        }
        if i == 6 {
            a.tab = 0;
            a.settings[1] = false;
            a.stats.clear();
        }
        if i == 7 {
            a.tab = 4;
            a.visibility = 3;
            a.dock = EDGES[2];
        }
        if i == 9 {
            a.tab = 6;
            a.month = month_index(2027, 1);
            a.selected = 15;
        }
        if i == 8 {
            a.progress = 0.
        }
        if i == 10 {
            a.dock = EDGES[0];
            a.tab = 4;
            a.visibility = 1;
            a.settings[0] = true;
        }
        if i == 11 {
            a.tab = 5;
            // Match the panel's worker apartment, independent of the UI's OLE thread.
            a.bt = std::thread::spawn(bluetooth::read)
                .join()
                .unwrap_or_default();
            a.bt_checked = now();
        }
        let (w, h) = a.render(&mut p);
        p.save(&format!("work/view{}.bmp", i), w, h);
    }
}

#[cfg(test)]
mod controls {
    use super::*;
    fn setup(key: &str) -> (App, Paint, Sender<Cmd>, Receiver<Cmd>) {
        let dir = std::env::temp_dir().join(format!(
            "drift-test-{}-{}-{}",
            std::process::id(),
            key,
            ms()
        ));
        let mut a = App::init(dir);
        a.progress = 1.;
        a.expanded = true;
        let p = unsafe { Paint::new(1.25) };
        let (tx, rx) = channel();
        (a, p, tx, rx)
    }
    fn click(a: &mut App, p: &mut Paint, tx: &Sender<Cmd>, id: Act) {
        a.render(p);
        let (_, x, y, w, h) = *a
            .hits
            .iter()
            .find(|v| v.0 == id)
            .unwrap_or_else(|| panic!("missing {id:?}"));
        a.mx = x + w / 2.;
        a.my = y + h / 2.;
        assert_eq!(a.hit(a.mx, a.my), id);
        assert!(a.act(id, tx));
    }
    #[test]
    fn controls_and_persistence() {
        let (mut a, mut p, tx, _rx) = setup("settings");
        macro_rules! hit {
            ($a:expr) => {
                click(&mut a, &mut p, &tx, $a)
            };
        }
        for i in 0..5 {
            hit!(Act::Tab(i));
            assert_eq!(a.tab, i)
        }
        for i in 0..6 {
            let old = a.settings[i];
            hit!(Act::Setting(i));
            assert_ne!(a.settings[i], old)
        }
        for i in 0..3 {
            hit!(Act::Color(i));
            assert_eq!(a.color, i)
        }
        hit!(Act::Pin);
        assert!(a.pinned);
        hit!(Act::Pin);
        assert!(!a.pinned);
        for mode in [0, 2, 1] {
            hit!(Act::Visibility(mode));
            assert_eq!(App::init(a.dir.clone()).visibility, mode);
        }
        let b = App::init(a.dir.clone());
        assert_eq!(a.settings, b.settings);
        assert_eq!(b.color, 2);
        hit!(Act::Tab(1));
        for m in [15, 25, 45, 60] {
            hit!(Act::Preset(m));
            assert_eq!(a.timer.minutes, m)
        }
        hit!(Act::Minutes(-1));
        assert_eq!(a.timer.minutes, 59);
        hit!(Act::Minutes(1));
        hit!(Act::Start);
        assert!(a.timer.end > 0);
        hit!(Act::Start);
        assert!(a.timer.paused > 0);
        hit!(Act::Start);
        hit!(Act::Reset);
        assert_eq!(a.timer.end, 0);
        hit!(Act::Close);
        assert!(!a.expanded);
    }
    #[test]
    fn activity_and_shelf() {
        let (mut a, mut p, tx, _rx) = setup("shelf");
        macro_rules! hit {
            ($a:expr) => {
                click(&mut a, &mut p, &tx, $a)
            };
        }
        let path = a.dir.join("keep.txt");
        fs::write(&path, "ok").unwrap();
        a.add_files(vec![path.clone(), path.clone(), a.dir.join("other")]);
        assert_eq!(a.files.len(), 2);
        hit!(Act::Remove(0));
        assert_eq!(fs::read_to_string(&path).unwrap(), "ok");
        assert_eq!(App::init(a.dir.clone()).files.len(), 1);
        hit!(Act::Tab(2));
        hit!(Act::Setting(1));
        a.stats.insert((day(now()), "Demo".into()), 42);
        hit!(Act::Week(true));
        hit!(Act::Alert(0));
        assert!(a.alerts.contains("Demo"));
        hit!(Act::Week(false));
        hit!(Act::Tab(4));
        hit!(Act::Clear);
        assert!(!a.stats.is_empty());
        hit!(Act::Clear);
        assert!(a.stats.is_empty());
        assert!(!a.act(Act::Quit, &tx))
    }
    #[test]
    fn bluetooth_controls() {
        let (mut a, mut p, tx, _rx) = setup("bluetooth");
        click(&mut a, &mut p, &tx, Act::Tab(5));
        assert_eq!(a.tab, 5);
        a.bt_due = 123;
        click(&mut a, &mut p, &tx, Act::BtRefresh);
        assert_eq!(a.bt_due, 0);
        assert!(a.hits.iter().any(|v| v.0 == Act::BtSettings));
        a.bt.devices = vec![bluetooth::Device::default(); 8];
        a.scroll(7);
        assert_eq!(a.offset, 4);
        a.tab(4);
        assert_eq!(a.offset, 0);
    }
    #[test]
    fn player_and_apps() {
        let (mut a, mut p, tx, rx) = setup("player");
        macro_rules! hit {
            ($a:expr) => {
                click(&mut a, &mut p, &tx, $a)
            };
        }
        a.media = Media {
            connected: true,
            title: "Example".into(),
            artist: "Test".into(),
            end: 300,
            pos: 20,
            seek: true,
            ..Default::default()
        };
        hit!(Act::Toggle);
        hit!(Act::Next);
        hit!(Act::Prev);
        hit!(Act::Seek);
        assert!(matches!(rx.recv().unwrap(), Cmd::Toggle));
        assert!(matches!(rx.recv().unwrap(), Cmd::Next));
        assert!(matches!(rx.recv().unwrap(), Cmd::Previous));
        assert!(matches!(rx.recv().unwrap(), Cmd::Seek(150)));
        hit!(Act::Setting(1));
        assert!(a.settings[1]);
        a.stats.insert((day(now()), "Editor".into()), 120);
        a.render(&mut p);
        assert!(a.hits.iter().any(|v| v.0 == Act::Switch(0)));
        hit!(Act::Tab(6));
        let idx = a.month;
        hit!(Act::Month(1));
        assert_eq!(a.month, idx + 1);
        hit!(Act::SelectDate(14));
        assert_eq!(a.selected, 14);
        hit!(Act::Month(-1));
        assert_eq!(a.month, idx);
        hit!(Act::Today);
        assert_eq!(a.selected, local_date().2);
        hit!(Act::Tab(4));
        hit!(Act::Visibility(3));
        assert_eq!(a.visibility, 3);
        for i in 0..4 {
            hit!(Act::Dock(i));
            assert_eq!(App::init(a.dir.clone()).dock, EDGES[i]);
        }
    }
    #[test]
    fn check_drop_formats() {
        unsafe {
            OleInitialize(0);
            let path = std::env::current_exe().unwrap();
            let obj = drop::shell_data(&path.to_string_lossy()).unwrap();
            assert!(drop::check_data(obj, &path));
            release(obj);
            OleUninitialize();
        }
    }
}

#[cfg(test)]
mod visibility_tests {
    use super::*;
    #[test]
    fn smart_edge_and_recovery() {
        let mut a = App::default();
        a.visibility = 1;
        a.settings[0] = true;
        assert!(!a.should_hide(false, false, false, 0));
        assert!(a.should_hide(true, false, false, 1));
        assert!(a.should_hide(true, true, true, 20));
        assert!(a.should_hide(true, true, false, 40));
        assert!(a.should_hide(true, true, false, 200));
        assert!(a.should_hide(true, false, false, 205));
        assert!(a.should_hide(true, true, false, 210));
        assert!(a.should_hide(true, true, false, 329));
        assert!(!a.should_hide(true, true, false, 330));
        assert!(a.expanded);
        a.expand(false);
        a.blocked = false;
        a.visibility = 2;
        assert!(a.should_hide(false, true, false, 800));
        assert!(a.should_hide(false, true, false, 1400));
        a.hidden = true;
        a.show();
        assert!(a.hidden);
        assert!(!a.should_hide(true, false, false, 1600));
        a.settings[2] = true;
        a.full = true;
        a.keep = 0;
        assert!(a.should_hide(true, false, false, 1700));
        a.pinned = true;
        assert!(!a.should_hide(true, false, false, 1800));
    }
    #[test]
    fn completing_scan_does_not_scroll_the_inbox() {
        let mut a = App::default();
        let (tx, rx) = channel();
        a.bt_rx = Some(rx);
        a.tab(3);
        a.offset = 3;
        tx.send(bluetooth::Snapshot::default()).unwrap();
        a.bt_tick(100);
        assert_eq!(a.offset, 3);
        assert!(a.bt_rx.is_none());
        assert_eq!(a.bt_due, 15100);
        a.bt_tick(16000);
        assert!(a.bt_rx.is_none());
    }
    #[test]
    fn ctrl_zone_rearms_and_ignores_plain_hover_setting() {
        let mut a = App::default();
        a.visibility = 1;
        a.settings[0] = false;
        assert!(App::ctrl_zone(115., 30., true));
        assert!(App::ctrl_zone(-120., 0., true));
        assert!(!App::ctrl_zone(-121., 1., true));
        assert!(!App::ctrl_zone(0., 33., true));
        assert!(!App::ctrl_zone(0., 1., false));
        assert!(a.should_hide(true, true, false, 10));
        assert!(!a.should_hide(true, true, false, 130));
        assert!(a.expanded);
        assert!(!a.should_hide(true, false, false, 160));
        assert!(a.expanded);
        a.expand(false);
        a.progress = 0.;
        assert!(a.blocked);
        a.full = true;
        a.settings[2] = true;
        assert!(a.should_hide(true, true, false, 190));
        assert!(!a.should_hide(true, true, false, 320));
        assert!(a.expanded);
        assert!(!a.should_hide(true, false, false, 1100));
        a.expand(false);
        a.visibility = 2;
        assert!(a.should_hide(true, true, false, 1300));
        assert!(a.should_hide(true, true, false, 1700));
        assert!(!a.expanded);
    }
    #[test]
    fn dock_bounds_and_drag() {
        let work = Rect {
            l: 10,
            t: 18,
            r: 1920,
            b: 1016,
        };
        for (i, d) in EDGES.iter().copied().enumerate() {
            let mut a = App {
                dock: d,
                scale: 1.25,
                work,
                ..App::default()
            };
            let r = a.strip();
            let p = d.position(work, 538, 543);
            assert!(r.l >= p.x && r.r <= p.x + 538 && r.t >= p.y && r.b <= p.y + 543);
            assert!(match i {
                0 => p.y == 18,
                1 => p.x == 10,
                2 => p.x + 538 == 1920,
                _ => p.y + 543 == 1016,
            });
            a.origin = p;
            a.pointer(Point {
                x: p.x + 125,
                y: p.y + 50,
            });
            assert_eq!((a.mx, a.my), (99., 40.));
        }
        let mut a = App {
            work,
            scale: 1.,
            tab: 4,
            ..App::default()
        };
        a.move_panel(Point { x: 1, y: 1 });
        assert!(!a.moving);
        a.move_panel(Point { x: 420, y: 261 });
        assert!(a.moving);
        let p = a.dock.position(work, 430, 434);
        assert!((p.x - 420).abs() <= 1 && (p.y - 261).abs() <= 1);
        a.move_panel(Point { x: -900, y: 9000 });
        assert_eq!(a.dock, Dock(0, 10000));
    }
    #[test]
    fn ghost_is_interactive_only_when_open() {
        let mut a = App {
            visibility: 3,
            ..App::default()
        };
        assert!(a.ghost());
        assert!(!a.should_hide(true, true, false, 100));
        assert!(a.ghost());
        assert!(!a.should_hide(true, true, false, 230));
        assert!(a.expanded && !a.ghost());
        a.expand(false);
        assert!(a.ghost());
        a.reveal_from_tray(true);
        assert_eq!(a.tab, 4);
        assert!(!a.ghost());
    }
    #[test]
    fn strip_intersection() {
        assert!(overlaps_strip(
            Rect {
                l: -8,
                t: -8,
                r: 1928,
                b: 1050
            },
            1920,
            100,
            32
        ));
        assert!(overlaps_strip(
            Rect {
                l: 0,
                t: 0,
                r: 960,
                b: 1080
            },
            1920,
            100,
            32
        ));
        assert!(!overlaps_strip(
            Rect {
                l: 0,
                t: 40,
                r: 1920,
                b: 800
            },
            1920,
            100,
            32
        ));
        assert!(!overlaps_strip(
            Rect {
                l: 1920,
                t: 0,
                r: 3840,
                b: 1080
            },
            1920,
            100,
            32
        ));
    }
}
#[cfg(test)]
mod usability {
    use super::*;
    #[test]
    fn clock_preserves_minutes_and_meridiem() {
        for (h, m, expected) in [
            (0, 0, "12:00 AM"),
            (0, 1, "12:01 AM"),
            (9, 3, "9:03 AM"),
            (11, 59, "11:59 AM"),
            (12, 0, "12:00 PM"),
            (12, 30, "12:30 PM"),
            (16, 1, "4:01 PM"),
            (23, 59, "11:59 PM"),
        ] {
            assert_eq!(wall_time(h, m), expected)
        }
        assert_eq!(time_str(1500), "25:00");
    }
    #[test]
    fn tray_does_not_pin_and_can_dismiss() {
        let mut a = App::default();
        a.visibility = 2;
        a.reveal_from_tray(false);
        assert!(a.expanded && !a.pinned);
        a.reveal_from_tray(false);
        assert!(!a.expanded && a.should_hide(true, false, false, 0));
        a.reveal_from_tray(true);
        assert!(a.expanded && !a.pinned && a.tab == 4);
    }
    #[test]
    fn black_strip() {
        let mut a = App::default();
        let mut p = unsafe { Paint::new(1.) };
        a.render(&mut p);
        let pixel = unsafe { *((p.buf as *const u32).add(6 * p.width as usize + 46)) };
        assert_eq!(pixel, 0xff000000);
    }
}
