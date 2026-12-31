use super::win::*;
use std::{sync::mpsc::*, thread, time::Duration};
#[derive(Default, Clone, PartialEq, Debug)]
pub struct Media {
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub pos: i64,
    pub end: i64,
    pub seek: bool,
    pub cover: std::sync::Arc<Vec<u8>>,
    pub connected: bool,
}
#[derive(Clone, Copy)]
pub enum Cmd {
    Next,
    Previous,
    Toggle,
    Seek(i64),
    Refresh,
}
pub(crate) struct Obj(pub(crate) H);
impl Drop for Obj {
    fn drop(&mut self) {
        unsafe { release(self.0) }
    }
}
impl Obj {
    pub(crate) unsafe fn new(name: &str, id: u128) -> Option<Self> {
        let mut s = 0;
        let mut o = 0;
        WindowsCreateString(w(name).as_ptr(), name.len() as u32, &mut s);
        RoGetActivationFactory(s, &guid(id), &mut o);
        WindowsDeleteString(s);
        (o != 0).then_some(Self(o))
    }
    pub(crate) unsafe fn query(&self, id: u128) -> Option<Self> {
        let mut o = 0;
        slot::<extern "system" fn(H, &Guid, &mut H) -> i32>(self.0, 0)(self.0, &guid(id), &mut o);
        (o != 0).then_some(Self(o))
    }
    pub(crate) unsafe fn get<T: Default>(&self, i: usize) -> Option<T> {
        let mut o = T::default();
        let r = slot::<extern "system" fn(H, &mut T) -> i32>(self.0, i)(self.0, &mut o);
        (r >= 0).then_some(o)
    }
    pub(crate) unsafe fn child(&self, i: usize) -> Option<Self> {
        let o = self.get(i)?;
        (o != 0).then_some(Self(o))
    }
    pub(crate) unsafe fn arg(&self, i: usize, a: H) -> Option<Self> {
        let mut o = 0;
        slot::<extern "system" fn(H, H, &mut H) -> i32>(self.0, i)(self.0, a, &mut o);
        (o != 0).then_some(Self(o))
    }
    unsafe fn wait<T: Default>(&self) -> Option<T> {
        let asyncinfo = self.query(0x00000036_0000_0000_c000_000000000046)?;
        for _ in 0..100 {
            match asyncinfo.get::<i32>(7)? {
                1 => return self.get(8),
                0 => thread::sleep(Duration::from_millis(8)),
                _ => return None,
            }
        }
        None
    }
    unsafe fn finish(self) -> Option<Self> {
        let o = self.wait::<H>()?;
        (o != 0).then_some(Self(o))
    }
    pub(crate) unsafe fn string(&self, i: usize) -> String {
        let h = self.get(i).unwrap_or(0);
        if h == 0 {
            return String::new();
        }
        let mut n = 0;
        let p = WindowsGetStringRawBuffer(h, &mut n);
        let s = if n == 0 {
            String::new()
        } else {
            String::from_utf16_lossy(std::slice::from_raw_parts(p, n.min(512) as usize))
        };
        WindowsDeleteString(h);
        s
    }
    unsafe fn art(&self) -> Option<Vec<u8>> {
        let stream = self
            .child(15)?
            .child(6)?
            .finish()?
            .query(0x905a0fe1_bc53_11df_8c49_001e4fc686da)?;
        let n = stream.get::<u64>(6)? as usize;
        if !(1..=2500000).contains(&n) {
            return None;
        }
        let input = stream.arg(8, 0)?;
        let factory = Obj::new(
            "Windows.Storage.Streams.DataReader",
            0xd7527847_57da_4e15_914c_06806699a098,
        )?;
        let reader = factory.arg(6, input.0)?;
        if reader.arg(29, n)?.wait::<u32>()? != n as u32 {
            return None;
        }
        let mut data = vec![0u8; n];
        let hr = slot::<extern "system" fn(H, u32, *mut u8) -> i32>(reader.0, 14)(
            reader.0,
            n as u32,
            data.as_mut_ptr(),
        );
        (hr >= 0).then_some(data)
    }
}
unsafe fn manager() -> Option<Obj> {
    Obj::new(
        "Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager",
        0x2050c4ee_11a0_57de_aed7_c97c70338245,
    )?
    .child(6)?
    .finish()
}
unsafe fn read(session: &Obj, old: &Media) -> Option<Media> {
    let info = session.child(9)?;
    let props = session.child(7)?.finish()?;
    let mut m = Media {
        title: props.string(6),
        artist: props.string(9),
        playing: info.get::<i32>(7)? == 4,
        connected: true,
        ..Default::default()
    };
    if m.artist.is_empty() {
        m.artist = session
            .string(6)
            .rsplit('!')
            .next()
            .unwrap_or("")
            .trim_end_matches(".exe")
            .into()
    }
    if old.title == m.title && old.artist == m.artist {
        m.cover = old.cover.clone()
    } else {
        m.cover = std::sync::Arc::new(props.art().unwrap_or_default())
    }
    if let Some(t) = session.child(8) {
        m.end = t.get::<i64>(7).unwrap_or(0) / 10000000;
        m.pos = t.get::<i64>(10).unwrap_or(0) / 10000000;
        if m.playing {
            let epoch = t.get::<i64>(11).unwrap_or(0) / 10000000 - 11644473600;
            let d = now() as i64 - epoch;
            if (0..86400).contains(&d) {
                m.pos += d
            }
        }
        m.pos = m.pos.clamp(0, m.end.max(0));
        m.seek = m.end > 0 && info.child(6).and_then(|o| o.get::<u8>(20)) == Some(1)
    }
    Some(m)
}
pub fn worker() -> (Sender<Cmd>, Receiver<(Media, bool)>) {
    let (tx, rx) = channel();
    let (result, events) = channel();
    thread::spawn(move || unsafe {
        RoInitialize(1);
        let mut mgr = manager();
        let mut old = Media::default();
        let mut cmd = Cmd::Refresh;
        let mut k = 0;
        loop {
            let mut failed = false;
            if mgr.is_none() && k % 10 == 0 {
                mgr = manager()
            }
            k += 1;
            let s = mgr.as_ref().and_then(|o| o.child(6));
            if !matches!(cmd, Cmd::Refresh) {
                failed = s
                    .as_ref()
                    .and_then(|o| match cmd {
                        Cmd::Seek(t) => o.arg(24, (t * 10000000) as H),
                        Cmd::Next => o.child(16),
                        Cmd::Previous => o.child(17),
                        _ => o.child(20),
                    })
                    .and_then(|op| op.wait::<u8>())
                    != Some(1);
                thread::sleep(Duration::from_millis(100));
            }
            let m = s.and_then(|o| read(&o, &old)).unwrap_or_default();
            if m != old || failed || k == 1 {
                old = m.clone();
                if result.send((m, failed)).is_err() {
                    break;
                }
            }
            cmd =
                match rx.recv_timeout(Duration::from_millis(if old.playing { 1000 } else { 2900 }))
                {
                    Ok(v) => v,
                    Err(RecvTimeoutError::Timeout) => Cmd::Refresh,
                    Err(_) => break,
                };
        }
    });
    (tx, events)
}
