//! Read Windows' own cached battery properties and resolve live Bluetooth endpoints.
//! No pairing, discovery requests, GATT writes or persistent device identifiers.
use super::{media::Obj, win::*};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Kind {
    Mouse,
    Headset,
    Keyboard,
    #[default]
    Other,
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Device {
    pub name: String,
    pub kind: Kind,
    pub percent: Option<u8>,
    pub connected: bool,
}
#[derive(Default, Debug)]
pub struct Snapshot {
    pub devices: Vec<Device>,
    pub failed: bool,
}
#[repr(C)]
struct Key(Guid, u32);
#[repr(C)]
struct Info {
    size: u32,
    class: Guid,
    instance: u32,
    reserved: H,
}
#[link(name = "setupapi")]
extern "system" {
    fn SetupDiGetClassDevsW(class: H, enumerator: *const u16, parent: H, flags: u32) -> H;
    fn SetupDiEnumDeviceInfo(set: H, index: u32, info: &mut Info) -> i32;
    fn SetupDiGetDevicePropertyW(
        set: H,
        d: &Info,
        key: &Key,
        typ: &mut u32,
        buf: *mut u8,
        cap: u32,
        len: &mut u32,
        flags: u32,
    ) -> i32;
    fn SetupDiGetDeviceInstanceIdW(set: H, d: &Info, buf: *mut u16, cap: u32, len: &mut u32)
        -> i32;
    fn SetupDiDestroyDeviceInfoList(set: H) -> i32;
}
const BATTERY: Key = Key(guid(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5), 2);
const CONTAINER: Key = Key(guid(0x8c7ed206_3f8a_4827_b3ab_ae9e1faefc6c), 2);
const NAME: Key = Key(guid(0xa45c254e_df1c_4efd_8020_67d146a850e0), 14);
const CATEGORY: Key = Key(guid(0x78c34fc8_104a_4aca_9ea4_524d52996e57), 90);
const ADDRESS: Key = Key(guid(0x2bd67d8b_8beb_48d5_87e0_6cda3428040a), 1);
struct Set(H);
impl Drop for Set {
    fn drop(&mut self) {
        unsafe {
            SetupDiDestroyDeviceInfoList(self.0);
        }
    }
}
impl Set {
    fn property(&self, d: &Info, key: &Key) -> Option<(u32, Vec<u8>)> {
        let (mut typ, mut len) = (0, 0);
        let mut buf = [0u8; 2048];
        if unsafe {
            SetupDiGetDevicePropertyW(
                self.0,
                d,
                key,
                &mut typ,
                buf.as_mut_ptr(),
                2048,
                &mut len,
                0,
            )
        } == 0
            || len > 2048
        {
            return None;
        }
        Some((typ, buf[..len as usize].to_vec()))
    }
    fn text(&self, d: &Info, key: &Key) -> String {
        if let Some((18 | 8210, v)) = self.property(d, key) {
            let chars: Vec<u16> = v
                .chunks_exact(2)
                .map(|b| u16::from_le_bytes([b[0], b[1]]))
                .collect();
            String::from_utf16_lossy(&chars)
                .trim_matches('\0')
                .replace('\0', " ")
        } else {
            String::new()
        }
    }
}
fn battery(typ: u32, v: &[u8]) -> Option<u8> {
    match (typ, v) {
        (3, [n]) if *n <= 100 => Some(*n),
        (7, [n, 0, 0, 0]) if *n <= 100 => Some(*n),
        _ => None,
    }
}
fn address(s: &str) -> String {
    let s = s
        .rsplit(['-', '_'])
        .next()
        .unwrap_or("")
        .split(['#', '\\'])
        .next()
        .unwrap_or("");
    let clean = s
        .chars()
        .filter(|c| *c != ':')
        .collect::<String>()
        .to_ascii_lowercase();
    if clean.len() == 12 && clean.bytes().all(|c| c.is_ascii_hexdigit()) {
        clean
    } else {
        String::new()
    }
}
fn kind(category: &str, name: &str) -> Kind {
    let s = format!("{category} {name}").to_ascii_lowercase();
    if s.contains("mouse") {
        Kind::Mouse
    } else if [
        "audio.",
        "headphone",
        "headset",
        "hands-free",
        "buds",
        "earphone",
        "airpods",
        "earpods",
    ]
    .iter()
    .any(|p| s.contains(p))
    {
        Kind::Headset
    } else if s.contains("keyboard") {
        Kind::Keyboard
    } else {
        Kind::Other
    }
}
#[derive(Default)]
struct Group {
    name: String,
    category: String,
    addr: Vec<String>,
    pct: Option<u8>,
    root: bool,
}
impl Group {
    fn merge(&mut self, root: bool, name: String, category: String, addr: String, pct: Option<u8>) {
        if !addr.is_empty() && !self.addr.contains(&addr) {
            self.addr.push(addr)
        }
        if !name.is_empty() && (self.name.is_empty() || root && !self.root) {
            self.name = name;
            self.root = root
        }
        if !category.is_empty() && category != "Unknown" && self.category.is_empty() {
            self.category = category
        }
        if pct.is_some() && (self.pct.is_none() || root) {
            self.pct = pct
        }
    }
}
// The battery can be on an audio service node rather than the named device.
fn nodes() -> (Vec<Group>, bool) {
    let mut groups = BTreeMap::<String, Group>::new();
    let mut ok = false;
    for class in ["BTHLE", "BTHENUM", "BTHLEDEVICE", "BTHHFENUM", "HID"] {
        let raw = unsafe { SetupDiGetClassDevsW(0, w(class).as_ptr(), 0, 6) };
        if raw == H::MAX || raw == 0 {
            continue;
        }
        if class == "BTHLE" || class == "BTHENUM" {
            ok = true
        }
        let set = Set(raw);
        let mut d = Info {
            size: std::mem::size_of::<Info>() as u32,
            class: guid(0),
            instance: 0,
            reserved: 0,
        };
        for i in 0..4096 {
            if unsafe { SetupDiEnumDeviceInfo(raw, i, &mut d) } == 0 {
                break;
            }
            let mut b = [0; 512];
            let mut n = 0;
            if unsafe { SetupDiGetDeviceInstanceIdW(raw, &d, b.as_mut_ptr(), 512, &mut n) } == 0 {
                continue;
            }
            let id = String::from_utf16_lossy(&b[..(n as usize).saturating_sub(1).min(512)])
                .to_ascii_uppercase();
            let root = id.starts_with("BTHLE\\DEV_") || id.starts_with("BTHENUM\\DEV_");
            let pct = set
                .property(&d, &BATTERY)
                .and_then(|(typ, b)| battery(typ, &b));
            if !root && pct.is_none() {
                continue;
            }
            let mut addr = address(&set.text(&d, &ADDRESS));
            if root && addr.is_empty() {
                addr = address(id.split('\\').nth(1).unwrap_or(""))
            }
            let group = if let Some((13, v)) = set
                .property(&d, &CONTAINER)
                .filter(|(_, bytes)| bytes.iter().any(|b| *b != 0))
            {
                format!("{:x?}", v)
            } else if !addr.is_empty() {
                addr.clone()
            } else {
                id
            };
            if class == "HID" && !groups.contains_key(&group) {
                continue;
            }
            groups.entry(group).or_default().merge(
                root,
                set.text(&d, &NAME),
                set.text(&d, &CATEGORY),
                addr,
                pct,
            );
        }
    }
    (groups.into_values().collect(), ok)
}
#[derive(Default)]
struct Live {
    addr: String,
    name: String,
}
unsafe fn connected(le: bool) -> Option<Vec<Live>> {
    let (class, iid) = if le {
        (
            "Windows.Devices.Bluetooth.BluetoothLEDevice",
            0x5f12c06b_3bac_43e8_ad16_563271bd41c2u128,
        )
    } else {
        (
            "Windows.Devices.Bluetooth.BluetoothDevice",
            0xc29e8e2f_4e14_4477_aa1b_b8b47e5b7eceu128,
        )
    };
    let radio = Obj::new(class, iid)?;
    let devices = Obj::new(
        "Windows.Devices.Enumeration.DeviceInformation",
        0xc17f100e_3a46_4a78_8013_769dc9b97390,
    )?;
    let mut query = 0;
    // GetDeviceSelectorFromConnectionStatus(Connected).
    let hr = slot::<extern "system" fn(H, i32, &mut H) -> i32>(radio.0, 7)(radio.0, 1, &mut query);
    if hr < 0 || query == 0 {
        return None;
    }
    let op = devices.arg(10, query);
    WindowsDeleteString(query);
    let op = op?;
    let status = op.query(0x00000036_0000_0000_c000_000000000046)?;
    for _ in 0..100 {
        match status.get::<i32>(7)? {
            0 => std::thread::sleep(std::time::Duration::from_millis(25)),
            1 => break,
            _ => return None,
        }
    }
    if status.get::<i32>(7)? != 1 {
        return None;
    }
    let list = op.child(8)?;
    let count = list.get::<u32>(7)?.min(128);
    let mut out = vec![];
    for i in 0..count {
        if let Some(d) = list.arg(6, i as H) {
            out.push(Live {
                addr: address(&d.string(6)),
                name: d.string(7),
            })
        }
    }
    Some(out)
}
fn assemble(groups: Vec<Group>, live: Vec<Live>) -> Vec<Device> {
    let mut result: Vec<Device> = vec![];
    let mut matches = vec![false; live.len()];
    for g in &groups {
        if g.name.is_empty() {
            continue;
        }
        let k = kind(&g.category, &g.name);
        let mut active = false;
        for (i, ep) in live.iter().enumerate() {
            if !ep.addr.is_empty() && g.addr.contains(&ep.addr)
                || (ep.addr.is_empty() || g.addr.is_empty())
                    && g.name.eq_ignore_ascii_case(&ep.name)
                    && groups
                        .iter()
                        .filter(|o| o.name.eq_ignore_ascii_case(&ep.name))
                        .count()
                        == 1
            {
                active = true;
                matches[i] = true;
            }
        }
        if !active {
            continue;
        }
        result.push(Device {
            name: g.name.clone(),
            kind: k,
            percent: g.pct,
            connected: active,
        });
    }
    for (i, d) in live.iter().enumerate() {
        if !matches[i]
            && !d.name.is_empty()
            && !result.iter().any(|r| r.name.eq_ignore_ascii_case(&d.name))
        {
            result.push(Device {
                name: d.name.clone(),
                kind: kind("", &d.name),
                connected: true,
                percent: None,
            });
        }
    }
    result.sort_by_key(|d| {
        (
            !d.connected,
            d.percent.is_none(),
            d.kind,
            d.name.to_lowercase(),
        )
    });
    result
}
pub fn read() -> Snapshot {
    unsafe {
        let (groups, ok) = nodes();
        let mut endpoints = vec![];
        let mut queried = false;
        if RoInitialize(1) >= 0 {
            for le in [true, false] {
                if let Some(v) = connected(le) {
                    queried = true;
                    endpoints.extend(v)
                }
            }
            RoUninitialize();
        }
        let failed = !queried || (!ok && endpoints.is_empty());
        Snapshot {
            devices: assemble(groups, endpoints),
            failed,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zero_is_valid_but_unknown_is_not() {
        assert_eq!(battery(3, &[0]), Some(0));
        assert_eq!(battery(3, &[100]), Some(100));
        assert_eq!(battery(3, &[255]), None);
        assert_eq!(battery(3, &[]), None)
    }
    #[test]
    fn audio_and_mouse() {
        let mut g = Group::default();
        g.merge(
            false,
            "Example Hands-Free AG".into(),
            "".into(),
            "".into(),
            Some(57),
        );
        g.merge(
            true,
            "Example".into(),
            "Audio.Headphone".into(),
            "112233445566".into(),
            None,
        );
        let mut mouse = Group::default();
        mouse.merge(
            true,
            "Pointer".into(),
            "Input.Mouse".into(),
            "123456789012".into(),
            Some(95),
        );
        let v = assemble(
            vec![mouse, g],
            vec![Live {
                addr: address("Bluetooth#other-11:22:33:44:55:66"),
                name: "Example".into(),
            }],
        );
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].kind, Kind::Headset);
        assert_eq!(v[0].percent, Some(57));
        assert!(v[0].connected);
        assert!(assemble(
            vec![Group {
                name: "Paired mouse".into(),
                pct: Some(99),
                ..Default::default()
            }],
            vec![]
        )
        .is_empty());
    }
}
