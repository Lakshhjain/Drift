use super::*;
const FG: u32 = 0xfff2f5fa;
const DIM: u32 = 0xff9ba6b8;
const MUTED: u32 = 0xff748093;
const EDGE: u32 = 0xff262626;
const CARD: u32 = 0xff151515;
const HOT: u32 = 0xff282828;
const BG: u32 = 0xff000000;
const INK: u32 = 0xff101821;
const ACC: [u32; 3] = [0xff89dafa, 0xffbaa8ff, 0xff78e0ba];
const CO: [u32; 6] = [
    0xff75dfc0, 0xffffac80, 0xff95c6ff, 0xffbc9cff, 0xfff5ca66, 0xffeb84a5,
];
fn shade(c: u32, a: u32) -> u32 {
    (a << 24) | (c & 0xffffff)
}
impl App {
    fn accent(&self) -> u32 {
        ACC[self.color]
    }
    fn area(&mut self, a: Act, x: f32, y: f32, w: f32, h: f32) {
        self.hits.push((a, x, y, w, h))
    }
    fn button(
        &mut self,
        p: &mut Paint,
        a: Act,
        s: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        style: i32,
    ) {
        let over = self.hover == a;
        let color = self.accent();
        let (bg, fg) = match style {
            1 => (if over { 0xffcbecff } else { color }, INK),
            2 => (shade(color, if over { 58 } else { 33 }), color),
            3 => (if over { HOT } else { 0 }, if over { FG } else { DIM }),
            _ => (if over { HOT } else { CARD }, FG),
        };
        self.area(a, x, y, w, h);
        let dy = if self.press == a { 1.5 } else { 0. };
        p.fill(x, y + dy, w, h, if h >= 36. { 13. } else { 9. }, bg);
        p.text(
            s,
            x + 3.,
            y + h / 2. - 1. + dy,
            w - 6.,
            if h >= 36. { 14 } else { 12 },
            1,
            fg,
            1,
        )
    }
    fn icon_btn(&mut self, p: &mut Paint, a: Act, id: u32, x: f32, y: f32, size: f32, on: bool) {
        let hot = self.hover == a;
        self.area(a, x - size / 2., y - size / 2., size, size);
        p.fill(
            x - size / 2.,
            y - size / 2.,
            size,
            size,
            9.,
            if hot {
                HOT
            } else if on {
                shade(self.accent(), 32)
            } else {
                0
            },
        );
        p.icon(
            id,
            x,
            y + if self.press == a { 1.5 } else { 0. },
            if size >= 32. { 16 } else { 14 },
            if on {
                self.accent()
            } else if hot {
                FG
            } else {
                DIM
            },
        )
    }
    fn wave(&self, p: &Paint, x: f32, y: f32) {
        for (i, v) in [4., 10., 16., 7., 12., 5.].into_iter().enumerate() {
            let h = if self.media.playing && !self.settings[4] {
                4. + 12.
                    * ((ms() % 60000) as f32 * 0.009 + i as f32 * 1.63)
                        .sin()
                        .abs()
            } else {
                v
            };
            p.fill(x + i as f32 * 4., y - h / 2., 2.4, h, 1.2, self.accent())
        }
    }
    pub fn size(&self) -> (f32, f32) {
        let size = match self.tab {
            0 if self.settings[1] && (1..=2).contains(&self.quick.len()) => 284.,
            0 => 339.,
            6 => 367.,
            1 => 309.,
            2 => 370.,
            3 => {
                if self.files.is_empty() || self.dragging {
                    233.
                } else {
                    326.
                }
            }
            5 => match self.bt.devices.len() {
                0 => 279.,
                n => 178. + 49. * n.min(4) as f32,
            },
            _ => 428.,
        };
        (if self.settings[5] { 154. } else { 194. }, size)
    }
    pub fn render(&mut self, p: &mut Paint) -> (i32, i32) {
        self.hits.clear();
        if self.tab == 0 && self.progress >= 0.22 && !matches!(self.press, Act::Switch(_)) {
            let t = now();
            if !self.settings[1] {
                self.quick.clear();
                self.ranked_at = 0;
            } else if self.ranked_at == 0 || t / 60 != self.ranked_at / 60 {
                self.quick = top_apps(&self.stats, &day(t), &day(t - 6 * 86400));
                self.ranked_at = t;
            }
        }
        let (small, h) = self.size();
        let q = self.progress;
        let width = small + (428. - small) * q;
        let height = 32.
            + (if self.height_now > 0. {
                self.height_now
            } else {
                h
            } - 32.)
                * q;
        let sc = p.scale;
        let c = self.accent();
        p.start(1., 0.);
        let lip = if self.dock.1 == 0 { 24. } else { 0. };
        let radius = 15. + q * 8.;
        for i in 1..6 {
            p.fill(
                1.,
                -lip,
                width - 2.,
                height + lip + i as f32,
                radius,
                0x11000000,
            );
        }
        p.fill(0., -lip, width, height + lip, radius, BG);
        p.stroke(
            0.5,
            0.5 - lip,
            width - 1.,
            height + lip - 1.,
            radius,
            0xff292929,
            1.,
        );
        p.clip(0., -lip, width, height + lip, radius);
        if q < 0.22 {
            self.wave(p, 15., 16.);
            let active = self.timer.end > 0 || self.timer.paused > 0 || self.timer.done;
            let label = if active {
                time_str(self.timer.remaining(now()))
            } else if self.media.connected {
                self.media.title.clone()
            } else {
                clock(now())
            };
            p.text(&label, 39., 15., width - 79., 13, 1, FG, 1);
            if active {
                p.arc(width - 23., 16., 7., -90., 360., EDGE, 2.5);
                p.arc(
                    width - 23.,
                    16.,
                    7.,
                    -90.,
                    360. * self.timer.remaining(now()) as f32 / (self.timer.minutes * 60) as f32,
                    c,
                    2.5,
                )
            } else if !self.files.is_empty() {
                p.icon(0xe896, width - 25., 16., 15, DIM);
                p.dot(width - 16., 10., 2.5, c)
            } else {
                p.line(width - 28., 15., width - 24., 19., DIM, 1.6);
                p.line(width - 24., 19., width - 20., 15., DIM, 1.6)
            }
        } else {
            p.move_by((width - 428.) / 2., (q - 1.) * 24.);
            let names = ["Music", "Focus", "Activity", "Inbox"];
            let xs = [8., 77., 146., 226., 355.];
            let widths = [68., 68., 79., 64., 31.];
            for i in 0..5 {
                let a = Act::Tab(i);
                let x = xs[i];
                let on = i == self.tab;
                let color = if on {
                    c
                } else if self.hover == a {
                    FG
                } else {
                    DIM
                };
                self.area(a, x, 10., widths[i], 31.);
                p.fill(
                    x,
                    10.,
                    widths[i],
                    31.,
                    10.,
                    if on {
                        shade(c, 30)
                    } else if self.hover == a {
                        CARD
                    } else {
                        0
                    },
                );
                p.icon(
                    [0xe8d6, 0xe916, 0xe9d2, 0xe896, 0xe713][i],
                    x + if i == 4 { 16. } else { 14. },
                    25.5,
                    15,
                    color,
                );
                if i < 4 {
                    p.text(names[i], x + 23., 24.5, widths[i] - 24., 12, 1, color, 0)
                }
                if (i == 1 && self.timer.end > 0) || (i == 3 && !self.files.is_empty()) {
                    p.dot(x + widths[i] - 5., 12., 2.5, c)
                }
            }
            self.icon_btn(p, Act::Tab(6), 0xe787, 306., 25., 30., self.tab == 6);
            self.icon_btn(p, Act::Tab(5), 0xe702, 338., 25., 30., self.tab == 5);
            if ms() < self.bt_due
                && self
                    .bt
                    .devices
                    .iter()
                    .any(|d| d.connected && d.percent.is_some_and(|v| v <= 20))
            {
                p.dot(348., 13., 3., 0xffffa05e);
            }
            self.icon_btn(
                p,
                Act::Pin,
                if self.pinned { 0xe77a } else { 0xe718 },
                403.,
                25.,
                30.,
                self.pinned,
            );
            p.line(18., 51., 410., 51., EDGE, 1.);
            let t = if self.settings[4] {
                1.
            } else {
                ((ms() - self.changed) as f32 / 155.).min(1.)
            };
            p.move_by(0., (1. - t).powi(2) * 8.);
            match self.tab {
                0 => self.music(p),
                1 => self.focus(p),
                2 => self.activity(p),
                3 => self.shelf(p),
                5 => self.batteries(p),
                6 => self.calendar(p),
                _ => self.options(p),
            }
            let label = match self.hover {
                Act::Tab(6) => "Calendar",
                Act::Tab(5) => "Bluetooth",
                Act::Tab(4) => "Settings",
                Act::Pin if self.pinned => "Unpin",
                Act::Pin => "Keep open",
                Act::Close if !self.moving => "Drag to move  /  Click to close",
                _ => "",
            };
            if !label.is_empty() && self.press == Act::None && self.toast_until <= ms() {
                let (x, y, w) = if self.hover == Act::Close {
                    (119., h - 43., 190.)
                } else {
                    ((self.mx - 46.).clamp(12., 324.), 43., 92.)
                };
                p.fill(x, y, w, 23., 8., 0xff262b30);
                p.text(label, x + 4., y + 11., w - 8., 11, 1, FG, 1);
            }
            if self.toast_until > ms() {
                p.fill(30., h - 55., 368., 36., 12., 0xff364156);
                p.text(&self.toast, 38., h - 38., 352., 13, 1, FG, 1)
            }
            self.area(Act::Close, 150., h - 19., 128., 19.);
            p.fill(
                190.,
                h - 10.,
                48.,
                3.,
                2.,
                if self.hover == Act::Close {
                    c
                } else {
                    0xff414957
                },
            )
        }
        (
            ((width + 2.) * sc).ceil() as i32,
            ((height + 6.) * sc).ceil() as i32,
        )
    }
    fn music(&mut self, p: &mut Paint) {
        let c = self.accent();
        let connected = self.media.connected;
        if q_full(self) {
            p.cover(21., 68., 59., c)
        } else {
            p.fill(21., 68., 59., 59., 11., CARD);
            self.wave(p, 40., 97.)
        }
        p.text(
            if connected {
                &self.media.title
            } else {
                "Nothing playing"
            },
            93.,
            84.,
            174.,
            16,
            1,
            FG,
            0,
        );
        p.text(
            if connected {
                &self.media.artist
            } else {
                "Windows media controls"
            },
            93.,
            108.,
            177.,
            12,
            0,
            DIM,
            0,
        );
        {
            self.icon_btn(p, Act::Prev, 0xe892, 291., 97., 34., false);
            self.icon_btn(p, Act::Next, 0xe893, 390., 97., 34., false);
            self.area(Act::Toggle, 318., 74., 46., 46.);
            p.dot(
                341.,
                97.,
                21.,
                if self.hover == Act::Toggle {
                    c
                } else if connected {
                    FG
                } else {
                    0xffbbd2e2
                },
            );
            p.icon(
                if self.media.playing { 0xe769 } else { 0xe768 },
                341.,
                97.,
                18,
                INK,
            );
        }
        let can = self.media.seek;
        let total = self.media.end.max(0) as u64;
        let position = if self.press == Act::Seek {
            (((self.mx - 65.) / 298.).clamp(0., 1.) * total as f32) as u64
        } else {
            self.media.pos.max(0) as u64
        };
        let v = position as f32 / total.max(1) as f32;
        p.text(
            &time_str(position),
            17.,
            147.,
            47.,
            if position > 3599 { 10 } else { 11 },
            1,
            DIM,
            0,
        );
        p.text(
            if total == 0 { "--:--" } else { "" },
            368.,
            147.,
            39.,
            11,
            1,
            DIM,
            2,
        );
        if total > 0 {
            p.text(
                &time_str(total),
                365.,
                147.,
                47.,
                if total > 3599 { 10 } else { 11 },
                1,
                DIM,
                2,
            )
        }
        p.fill(65., 146., 298., 4., 2., EDGE);
        p.fill(65., 146., 298. * v, 4., 2., c);
        if can {
            self.area(Act::Seek, 63., 137., 302., 22.);
            p.dot(
                65. + 298. * v,
                148.,
                if self.hover == Act::Seek { 5.5 } else { 3.5 },
                c,
            )
        }
        p.line(21., 167., 407., 167., EDGE, 1.);
        p.text("Most used", 21., 190., 150., 16, 1, FG, 0);
        if !self.settings[1] {
            p.fill(20., 212., 388., 101., 14., CARD);
            p.text("Show your most-used apps", 33., 237., 245., 14, 1, FG, 0);
            p.text(
                "Uses local activity on this PC.",
                33.,
                263.,
                228.,
                12,
                0,
                DIM,
                0,
            );
            self.button(
                p,
                Act::Setting(1),
                "Enable tracking",
                274.,
                244.,
                122.,
                33.,
                2,
            );
        } else {
            p.text("Last 7 days", 242., 191., 163., 12, 0, DIM, 2);
            if self.quick.is_empty() {
                p.fill(20., 212., 388., 101., 14., CARD);
                p.text("Tracking is on", 31., 248., 365., 15, 1, FG, 1);
                p.text(
                    "Use an app for a few seconds to see it here.",
                    31.,
                    275.,
                    365.,
                    12,
                    0,
                    DIM,
                    1,
                );
            } else {
                let max = self.quick[0].1 as f32;
                let wide = self.quick.len() == 1;
                for i in 0..self.quick.len() {
                    let x = 20. + (i % 2) as f32 * 198.;
                    let y = 209. + (i / 2) as f32 * 55.;
                    let w = if wide { 388. } else { 190. };
                    let act = Act::Switch(i);
                    self.area(act, x, y, w, 49.);
                    let (name, secs) = &self.quick[i];
                    let color = CO[i];
                    p.fill(
                        x,
                        y,
                        w,
                        49.,
                        12.,
                        if self.hover == act { HOT } else { CARD },
                    );
                    p.fill(x + 10., y + 10., 29., 29., 9., shade(color, 34));
                    let letter = name
                        .chars()
                        .next()
                        .unwrap_or('?')
                        .to_uppercase()
                        .to_string();
                    p.text(&letter, x + 10., y + 23., 29., 15, 1, color, 1);
                    let label = match name.as_str() {
                        "Code" => "VS Code",
                        "explorer" => "Explorer",
                        "msedge" => "Edge",
                        "brave" => "Brave",
                        "chrome" => "Chrome",
                        _ => name,
                    };
                    p.text(label, x + 48., y + 16., w - 116., 13, 1, FG, 0);
                    p.text(&elapsed(*secs), x + w - 66., y + 17., 55., 11, 0, DIM, 2);
                    p.fill(x + 48., y + 32., w - 60., 3., 1.5, 0xff323438);
                    p.fill(
                        x + 48.,
                        y + 32.,
                        (w - 60.) * (*secs as f32 / max),
                        3.,
                        1.5,
                        color,
                    );
                }
            }
        }
    }
    fn calendar(&mut self, p: &mut Paint) {
        let (ty, tm, td) = local_date();
        let (year, month) = (self.month / 12, self.month % 12 + 1);
        let c = self.accent();
        let first = first_col(year, month);
        let n = month_days(year, month);
        p.text(
            &format!("{} {}", MONTHS[(month - 1) as usize], year),
            21.,
            78.,
            205.,
            20,
            1,
            FG,
            0,
        );
        self.button(p, Act::Today, "Today", 253., 64., 68., 31., 2);
        self.icon_btn(p, Act::Month(-1), 0xe76b, 348., 79., 32., false);
        self.icon_btn(p, Act::Month(1), 0xe76c, 390., 79., 32., false);
        for (i, name) in ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
            .iter()
            .enumerate()
        {
            p.text(
                name,
                24. + i as f32 * 55.,
                116.,
                50.,
                12,
                1,
                if i >= 5 { c } else { DIM },
                1,
            );
        }
        p.line(21., 133., 407., 133., EDGE, 1.);
        let rows = (first + n + 6) / 7;
        let gap = 202. / rows as f32;
        for day in 1..=n {
            let k = day - 1 + first;
            let x = 49. + (k % 7) as f32 * 55.;
            let y = 139. + (k / 7) as f32 * gap + gap / 2.;
            let act = Act::SelectDate(day);
            self.area(act, x - 23., y - gap / 2., 46., gap);
            let today = (year, month, day) == (ty, tm, td);
            let selected = self.selected == day;
            if selected {
                p.dot(x, y, 15., c)
            } else if self.hover == act {
                p.dot(x, y, 15., HOT)
            }
            if today && !selected {
                p.arc(x, y, 14., 0., 360., c, 1.5);
            }
            p.text(
                &day.to_string(),
                x - 20.,
                y - 1.,
                40.,
                14,
                if selected || today { 1 } else { 0 },
                if selected {
                    INK
                } else if today {
                    c
                } else if k % 7 >= 5 {
                    DIM
                } else {
                    FG
                },
                1,
            );
        }
    }
    fn focus(&mut self, p: &mut Paint) {
        let c = self.accent();
        let t = now();
        let r = self.timer.remaining(t);
        let active = self.timer.end > 0 || self.timer.paused > 0;
        let status = if self.timer.done {
            "Session complete".into()
        } else if self.timer.end > 0 {
            format!("Focus until {}", clock(self.timer.end))
        } else if active {
            "Focus paused".into()
        } else {
            "Focus duration".into()
        };
        p.text(&status, 20., 78., 388., 14, 1, c, 1);
        p.text(&time_str(r), 51., 124., 326., 48, 1, FG, 1);
        if !active {
            self.icon_btn(p, Act::Minutes(-1), 0xe738, 68., 124., 38., true);
            self.icon_btn(p, Act::Minutes(1), 0xe710, 360., 124., 38., true)
        }
        for i in 0..61 {
            let x = 42. + 344. * i as f32 / 60.;
            let h = if i % 5 == 0 { 16. } else { 7. };
            p.fill(
                x,
                177. - h / 2.,
                2.6,
                h,
                1.4,
                if (i as u64) * self.timer.minutes <= r {
                    c
                } else {
                    EDGE
                },
            )
        }
        if !active {
            for (i, v) in [15, 25, 45, 60].into_iter().enumerate() {
                self.button(
                    p,
                    Act::Preset(v),
                    &format!("{} min", v),
                    34. + i as f32 * 91.,
                    201.,
                    86.,
                    30.,
                    if v == self.timer.minutes { 2 } else { 0 },
                )
            }
            self.button(
                p,
                Act::Start,
                if self.timer.done {
                    "Start again"
                } else {
                    "Start focus"
                },
                34.,
                243.,
                359.,
                40.,
                1,
            )
        } else {
            p.text(
                &format!("{} minute session", self.timer.minutes),
                20.,
                210.,
                388.,
                13,
                0,
                DIM,
                1,
            );
            self.button(p, Act::Reset, "Reset", 34., 238., 140., 42., 0);
            self.button(
                p,
                Act::Start,
                if self.timer.end > 0 {
                    "Pause"
                } else {
                    "Resume"
                },
                184.,
                238.,
                210.,
                42.,
                1,
            )
        }
    }
    fn activity(&mut self, p: &mut Paint) {
        let c = self.accent();
        p.text("Activity", 22., 77., 180., 18, 1, FG, 0);
        self.button(
            p,
            Act::Week(false),
            "Today",
            267.,
            64.,
            63.,
            29.,
            if self.week { 3 } else { 2 },
        );
        self.button(
            p,
            Act::Week(true),
            "7 days",
            335.,
            64.,
            70.,
            29.,
            if self.week { 2 } else { 3 },
        );
        let t = now();
        let dates: Vec<_> = (0..7).map(|i| day(t - (6 - i) * 86400)).collect();
        let mut bars = [0u64; 7];
        let mut list = BTreeMap::<String, u64>::new();
        for ((d, a), n) in &self.stats {
            if let Some(i) = dates.iter().position(|e| e == d) {
                bars[i] += n;
                if i == 6 || self.week {
                    *list.entry(a.clone()).or_default() += n
                }
            }
        }
        self.rows = list.into_iter().collect();
        self.rows.sort_by_key(|e| std::cmp::Reverse(e.1));
        let sum = self.rows.iter().map(|v| v.1).sum::<u64>();
        p.arc(91., 159., 48., 0., 360., EDGE, 10.);
        let mut angle = -90.;
        for (j, (_, v)) in self.rows.iter().enumerate() {
            let delta = *v as f32 / sum.max(1) as f32 * 360.;
            if delta > 3. {
                p.arc(91., 159., 48., angle, delta - 2., CO[j % 6], 10.)
            }
            angle += delta
        }
        p.text(&elapsed(sum), 45., 152., 92., 17, 1, FG, 1);
        p.text(
            if self.week { "7 days" } else { "Today" },
            46.,
            174.,
            90.,
            11,
            0,
            DIM,
            1,
        );
        let max = bars.iter().max().copied().unwrap_or(1).max(1);
        for i in 0..7 {
            let x = 182. + i as f32 * 34.;
            let h = (bars[i] as f32 / max as f32 * 77.).max(3.);
            p.fill(x, 183. - h, 16., h, 5., if i == 6 { c } else { 0xff465061 });
            p.text(
                ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
                    [local(t - (6 - i as u64) * 86400)[2] as usize],
                x - 5.,
                199.,
                26.,
                11,
                0,
                DIM,
                1,
            )
        }
        p.line(22., 222., 406., 222., EDGE, 1.);
        if !self.settings[1] {
            p.text(
                "Track active app time on this device",
                24.,
                249.,
                380.,
                15,
                1,
                FG,
                1,
            );
            p.text(
                "Stores app names and seconds for seven days.",
                20.,
                274.,
                388.,
                13,
                0,
                DIM,
                1,
            );
            self.button(
                p,
                Act::Setting(1),
                "Enable tracking",
                113.,
                297.,
                202.,
                38.,
                1,
            )
        } else if self.rows.is_empty() {
            p.text("Tracking is on", 20., 269., 388., 16, 1, FG, 1);
            p.text(
                "Use another app to start the chart.",
                20.,
                295.,
                388.,
                13,
                0,
                DIM,
                1,
            )
        } else {
            self.scroll_limits(p, self.rows.len(), 230., 346.);
            for j in self.offset..(self.offset + 4).min(self.rows.len()) {
                let y = 243. + (j - self.offset) as f32 * 29.;
                let (name, secs) = &self.rows[j];
                p.dot(29., y, 4., CO[j % 6]);
                p.text(name, 44., y, 205., 13, 1, FG, 0);
                p.text(&elapsed(*secs), 255., y, 97., 13, 0, DIM, 2);
                let on = self.alerts.contains(name);
                self.icon_btn(
                    p,
                    Act::Alert(j),
                    if on { 0xea8f } else { 0xe7ed },
                    381.,
                    y,
                    26.,
                    on,
                )
            }
        }
    }
    fn scroll_limits(&mut self, p: &mut Paint, n: usize, y: f32, b: f32) {
        if n > 4 {
            let h = (b - y) * 4. / n as f32;
            p.fill(404., y, 3., b - y, 2., EDGE);
            p.fill(
                404.,
                y + (b - y - h) * self.offset as f32 / (n - 4) as f32,
                3.,
                h.max(4.),
                2.,
                self.accent(),
            );
        }
    }
    fn shelf(&mut self, p: &mut Paint) {
        let c = self.accent();
        p.text("Inbox", 21., 80., 58., 18, 1, FG, 0);
        p.text(&self.files.len().to_string(), 81., 81., 37., 13, 1, c, 0);
        self.button(p, Act::Add, "+  Add files", 311., 65., 95., 30., 2);
        if self.files.is_empty() || self.dragging {
            let a = if self.dragging {
                "Release to add"
            } else {
                "Drop files here"
            };
            p.fill(
                21.,
                108.,
                386.,
                97.,
                15.,
                shade(c, if self.dragging { 37 } else { 12 }),
            );
            p.stroke(21., 108., 386., 97., 15., shade(c, 110), 1.);
            p.icon(0xe896, 214., 134., 24, c);
            p.text(a, 24., 159., 380., 15, 1, FG, 1);
            p.text(
                "Drag them back out to another app.",
                24.,
                183.,
                380.,
                12,
                0,
                DIM,
                1,
            );
            self.area(Act::Add, 21., 108., 386., 97.)
        } else {
            self.scroll_limits(p, self.files.len(), 108., 300.);
            for i in self.offset..(self.offset + 4).min(self.files.len()) {
                let y = 129. + (i - self.offset) as f32 * 49.;
                self.area(Act::File(i), 20., y - 23., 309., 46.);
                let f = &self.files[i];
                if self.hover == Act::File(i) {
                    p.fill(18., y - 22., 377., 45., 11., CARD)
                }
                let name = f.file_name().unwrap_or_default().to_string_lossy();
                let dir = f
                    .parent()
                    .and_then(|d| d.file_name())
                    .unwrap_or_default()
                    .to_string_lossy();
                p.icon(0xe8a5, 40., y, 21, c);
                p.text(&name, 65., y - 9., 251., 14, 1, FG, 0);
                p.text(&dir, 65., y + 10., 251., 12, 0, DIM, 0);
                self.icon_btn(p, Act::Reveal(i), 0xe721, 345., y, 28., false);
                self.icon_btn(p, Act::Remove(i), 0xe711, 380., y, 28., false)
            }
        }
    }
    fn batteries(&mut self, p: &mut Paint) {
        use bluetooth::Kind;
        let accent = self.accent();
        let busy = self.bt_rx.is_some();
        let count = self.bt.devices.len();
        let active = count;
        p.text("Bluetooth", 21., 77., 137., 19, 1, FG, 0);
        let heading = if busy {
            "Checking…".to_string()
        } else if active > 0 {
            format!("{} connected", active)
        } else {
            "".into()
        };
        p.text(
            &heading,
            163.,
            78.,
            203.,
            12,
            1,
            if active > 0 { accent } else { DIM },
            2,
        );
        self.icon_btn(p, Act::BtRefresh, 0xe72c, 391., 78., 30., busy);
        if count == 0 {
            p.fill(20., 104., 388., 93., 15., CARD);
            p.icon(0xe702, 49., 151., 26, accent);
            let headline = if busy {
                "Reading batteries…"
            } else if self.bt.failed {
                "Device list unavailable"
            } else {
                "No connected devices"
            };
            p.text(headline, 79., 137., 315., 16, 1, FG, 0);
            p.text(
                "Connect a Bluetooth accessory, then refresh.",
                79.,
                165.,
                315.,
                13,
                0,
                DIM,
                0,
            );
        } else {
            self.scroll_limits(p, count, 102., 294.);
            for i in self.offset..(self.offset + 4).min(count) {
                let d = &self.bt.devices[i];
                let y = 124. + (i - self.offset) as f32 * 49.;
                let pct = d.percent;
                let color = if pct.is_some_and(|n| n <= 20) {
                    0xffffa05e
                } else {
                    accent
                };
                let icon = match d.kind {
                    Kind::Mouse => 0xe962,
                    Kind::Headset => 0xe7f6,
                    Kind::Keyboard => 0xe765,
                    Kind::Other => 0xe702,
                };
                p.fill(
                    20.,
                    y - 19.,
                    38.,
                    38.,
                    11.,
                    if d.connected { shade(accent, 31) } else { CARD },
                );
                p.icon(icon, 39., y, 19, color);
                p.text(&d.name, 70., y - 9., 221., 14, 1, FG, 0);
                let state = if pct.is_some() {
                    "Connected"
                } else {
                    "Connected / No battery data"
                };
                p.text(
                    state,
                    70.,
                    y + 10.,
                    223.,
                    12,
                    0,
                    if d.connected { color } else { DIM },
                    0,
                );
                p.text(
                    &pct.map_or("—".to_owned(), |n| format!("{}%", n)),
                    296.,
                    y - 1.,
                    50.,
                    14,
                    1,
                    color,
                    2,
                );
                p.stroke(355., y - 7., 34., 14., 4., color, 1.3);
                p.fill(391., y - 3., 2.4, 6., 1., color);
                if let Some(value) = pct {
                    p.fill(358., y - 4., 28. * value as f32 / 100., 8., 2., color);
                }
            }
        }
        let foot = self.size().1 - 71.;
        p.line(20., foot, 407., foot, EDGE, 1.);
        let stamp = if self.bt_checked == 0 {
            "Waiting for Windows".into()
        } else {
            format!("Checked {}", clock(self.bt_checked))
        };
        p.text(&stamp, 21., foot + 27., 185., 12, 0, DIM, 0);
        self.button(
            p,
            Act::BtSettings,
            "Bluetooth settings",
            234.,
            foot + 11.,
            173.,
            33.,
            2,
        );
    }
    fn options(&mut self, p: &mut Paint) {
        let c = self.accent();
        p.text("Drift 1.4", 21., 78., 110., 18, 1, FG, 0);
        p.text(&clock(now()), 148., 78., 130., 15, 1, c, 1);
        p.text(
            if self.hotkey {
                "Ctrl + Alt + N"
            } else {
                "Use the tray icon"
            },
            275.,
            79.,
            128.,
            12,
            0,
            DIM,
            2,
        );
        for (i, s) in [
            "Open on hover",
            "Track app activity",
            "Hide in full screen",
            "Play alert sounds",
            "Reduce motion",
            "Compact width",
        ]
        .iter()
        .enumerate()
        {
            let y = 194. + i as f32 * 25.;
            self.area(Act::Setting(i), 20., y - 12., 386., 24.);
            let hot = self.hover == Act::Setting(i);
            if hot {
                p.fill(15., y - 12., 398., 24., 8., CARD)
            }
            p.text(s, 23., y - 1., 269., 14, 0, FG, 0);
            let on = self.settings[i];
            p.fill(368., y - 9., 36., 18., 10., if on { c } else { 0xff414957 });
            p.dot(
                if on { 395. } else { 377. },
                y,
                6.5,
                if on { INK } else { FG },
            )
        }
        p.text("Visibility", 21., 111., 86., 13, 1, FG, 0);
        for (i, name) in ["Always", "Smart", "Tray only", "Ghost"].iter().enumerate() {
            self.button(
                p,
                Act::Visibility(i),
                name,
                108. + i as f32 * 76.,
                97.,
                71.,
                29.,
                if self.visibility == i { 2 } else { 0 },
            );
        }
        let help = match self.visibility {
            0 => "Always visible. Drag the bottom handle to move.",
            1 => "Hold Ctrl over the strip position to reveal Drift.",
            3 => "Clicks pass through. Hold Ctrl over the strip to open.",
            _ => "Click the system tray icon to reveal Drift.",
        };
        p.text(help, 21., 138., 388., 12, 0, DIM, 0);
        p.text(
            if EDGES.contains(&self.dock) {
                "Position"
            } else {
                "Floating"
            },
            21.,
            165.,
            86.,
            13,
            1,
            FG,
            0,
        );
        for (i, name) in ["Top", "Left", "Right", "Bottom"].iter().enumerate() {
            self.button(
                p,
                Act::Dock(i),
                name,
                108. + i as f32 * 76.,
                151.,
                71.,
                28.,
                if self.dock == EDGES[i] { 2 } else { 0 },
            );
        }
        p.text("Accent", 23., 342., 140., 14, 0, FG, 0);
        for j in 0..3 {
            let x = 332. + j as f32 * 31.;
            self.area(Act::Color(j), x - 13., 330., 26., 26.);
            p.dot(x, 343., 8., ACC[j]);
            if self.color == j {
                p.arc(x, 343., 11., 0., 360., ACC[j], 1.5)
            }
        }
        self.button(p, Act::Folder, "Data folder", 20., 372., 119., 33., 0);
        self.button(p, Act::Clear, "Clear activity", 147., 372., 131., 33., 0);
        self.button(p, Act::Quit, "Quit Drift", 286., 372., 120., 33., 2)
    }
}
fn q_full(a: &App) -> bool {
    a.progress > 0.98
}
