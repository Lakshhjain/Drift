use super::win::*;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
pub const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
pub fn month_days(y: i32, m: i32) -> i32 {
    match m {
        2 if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
// Gregorian calendar, Monday in column zero.
pub fn first_col(y: i32, m: i32) -> i32 {
    let n = y - 1;
    (365 * n + n / 4 - n / 100 + n / 400 + (1..m).map(|i| month_days(y, i)).sum::<i32>()) % 7
}
pub fn local_date() -> (i32, i32, i32) {
    let l = local(now());
    (l[0] as i32, l[1] as i32, l[3] as i32)
}
pub fn month_index(y: i32, m: i32) -> i32 {
    y * 12 + m - 1
}
pub fn top_apps(stats: &Stats, today: &str, first: &str) -> Vec<(String, u64)> {
    let mut map = BTreeMap::<String, u64>::new();
    for ((date, app), secs) in stats {
        if date.as_str() >= first && date.as_str() <= today && *secs > 0 && !app.is_empty() {
            *map.entry(app.clone()).or_default() += secs;
        }
    }
    let mut rows: Vec<_> = map.into_iter().collect();
    rows.sort_by_key(|row| std::cmp::Reverse(row.1));
    rows.truncate(4);
    rows
}
pub fn time_str(t: u64) -> String {
    if t >= 3600 {
        format!("{}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60)
    } else {
        format!("{:02}:{:02}", t / 60, t % 60)
    }
}
pub fn elapsed(t: u64) -> String {
    if t >= 86400 {
        format!("{}d {}h", t / 86400, t / 3600 % 24)
    } else if t >= 3600 {
        format!("{}h {}m", t / 3600, t / 60 % 60)
    } else if t >= 60 {
        format!("{}m", t / 60)
    } else {
        format!("{}s", t)
    }
}
pub fn short(n: u64) -> String {
    if n >= 1000000 {
        format!("{:.1}M", n as f64 / 1e6)
    } else if n >= 1000 {
        format!("{:.1}k", n as f64 / 1e3)
    } else {
        n.to_string()
    }
}
pub fn day(t: u64) -> String {
    let l = local(t);
    format!("{:04}-{:02}-{:02}", l[0], l[1], l[3])
}
pub fn save(dir: &Path, name: &str, s: &str) {
    let path = dir.join(name);
    let temp = path.with_extension("tmp");
    if fs::write(&temp, s).is_ok() {
        let _ = fs::rename(temp, path);
    }
}
pub fn load(dir: &Path, name: &str) -> String {
    fs::read_to_string(dir.join(name)).unwrap_or_default()
}
pub type Stats = BTreeMap<(String, String), u64>;
pub fn stats(dir: &Path) -> Stats {
    let mut s = Stats::new();
    let oldest = day(now() - 6 * 86400);
    for line in load(dir, "activity.tsv").lines() {
        let a: Vec<_> = line.split('\t').collect();
        if a.len() == 3 && a[0] >= oldest.as_str() {
            s.insert(
                (a[0].into(), a[1].into()),
                a[2].parse::<u64>().unwrap_or(0).min(86400),
            );
        }
    }
    s
}
pub fn store_stats(dir: &Path, s: &Stats) {
    let mut content = String::new();
    let oldest = day(now() - 6 * 86400);
    for ((d, a), n) in s {
        if *d >= oldest {
            content += &format!("{}\t{}\t{}\n", d, a, n)
        }
    }
    save(dir, "activity.tsv", &content)
}
#[derive(Default, Clone)]
pub struct Timer {
    pub minutes: u64,
    pub end: u64,
    pub paused: u64,
    pub done: bool,
}
impl Timer {
    pub fn remaining(&self, t: u64) -> u64 {
        if self.done {
            0
        } else if self.end != 0 {
            self.end.saturating_sub(t)
        } else if self.paused > 0 {
            self.paused
        } else {
            self.minutes * 60
        }
    }
    pub fn toggle(&mut self, t: u64) {
        if self.end > 0 {
            self.paused = self.remaining(t);
            self.end = 0
        } else {
            self.done = false;
            self.end = t + self.remaining(t);
            self.paused = 0
        }
    }
    pub fn reset(&mut self) {
        self.end = 0;
        self.paused = 0;
        self.done = false
    }
    pub fn tick(&mut self, t: u64) -> bool {
        if self.end != 0 && t >= self.end {
            self.end = 0;
            self.done = true;
            true
        } else {
            false
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timer() {
        let mut t = Timer {
            minutes: 25,
            ..Default::default()
        };
        t.toggle(1);
        assert_eq!(t.remaining(61), 1440);
        t.toggle(61);
        assert_eq!(t.remaining(100), 1440);
        t.toggle(100);
        assert!(t.tick(1540));
        assert!(!t.tick(1541));
        t.reset();
        assert_eq!(t.remaining(1542), 1500)
    }
    #[test]
    fn gregorian_calendar() {
        assert_eq!(first_col(2026, 12), 1);
        assert_eq!(first_col(2027, 1), 4);
        assert_eq!(month_days(2100, 2), 28);
        assert_eq!(month_days(2000, 2), 29);
        assert_eq!(first_col(2026, 3), 6);
        assert_eq!(month_index(2026, 12) + 1, month_index(2027, 1));
    }
    #[test]
    fn ranking_uses_active_seconds() {
        let mut st = Stats::new();
        for (d, n, t) in [
            ("01", "old", 9000),
            ("03", "A", 15),
            ("04", "A", 20),
            ("04", "B", 30),
        ] {
            st.insert((d.into(), n.into()), t);
        }
        assert_eq!(
            top_apps(&st, "04", "03"),
            vec![("A".into(), 35), ("B".into(), 30)]
        );
        assert_eq!(top_apps(&st, "04", "04")[0].0, "B");
    }
}
