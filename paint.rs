use super::win::*;
use std::collections::HashMap;
#[link(name = "gdiplus", kind = "dylib")]
extern "system" {
    fn GdiplusShutdown(token: H);
    fn GdipDeleteBrush(h: H) -> i32;
    fn GdipDeletePen(h: H) -> i32;
    fn GdipDeletePath(h: H) -> i32;
    fn GdipDeleteFont(h: H) -> i32;
    fn GdipDeleteFontFamily(h: H) -> i32;
    fn GdipDeleteStringFormat(h: H) -> i32;
    fn GdiplusStartup(t: &mut H, input: &[H; 3], o: H) -> i32;
    fn GdipCreateBitmapFromScan0(x: i32, y: i32, s: i32, f: u32, p: H, o: &mut H) -> i32;
    fn GdipGetImageGraphicsContext(i: H, g: &mut H) -> i32;
    fn GdipSetSmoothingMode(g: H, m: i32) -> i32;
    fn GdipSetTextRenderingHint(g: H, m: i32) -> i32;
    fn GdipGraphicsClear(g: H, c: u32) -> i32;
    fn GdipDeleteGraphics(g: H) -> i32;
    fn GdipDisposeImage(i: H) -> i32;
    fn GdipCreateSolidFill(c: u32, b: &mut H) -> i32;
    fn GdipSetSolidFillColor(b: H, c: u32) -> i32;
    fn GdipCreatePath(m: i32, p: &mut H) -> i32;
    fn GdipResetPath(p: H) -> i32;
    fn GdipAddPathArc(p: H, x: f32, y: f32, a: f32, b: f32, s: f32, d: f32) -> i32;
    fn GdipClosePathFigure(p: H) -> i32;
    fn GdipFillPath(g: H, b: H, p: H) -> i32;
    fn GdipDrawPath(g: H, b: H, p: H) -> i32;
    fn GdipFillRectangle(g: H, b: H, x: f32, y: f32, a: f32, d: f32) -> i32;
    fn GdipCreatePen1(c: u32, width: f32, unit: i32, p: &mut H) -> i32;
    fn GdipSetPenColor(p: H, c: u32) -> i32;
    fn GdipSetPenWidth(p: H, s: f32) -> i32;
    fn GdipSetPenLineCap197819(p: H, a: i32, b: i32, d: i32) -> i32;
    fn GdipDrawLine(g: H, p: H, x: f32, y: f32, a: f32, b: f32) -> i32;
    fn GdipDrawArc(g: H, p: H, x: f32, y: f32, a: f32, b: f32, s: f32, d: f32) -> i32;
    fn GdipCreateFontFamilyFromName(s: *const u16, c: H, f: &mut H) -> i32;
    fn GdipCreateFont(f: H, size: f32, style: i32, u: i32, o: &mut H) -> i32;
    fn GdipCreateStringFormat(f: u32, l: u32, r: &mut H) -> i32;
    fn GdipSetStringFormatAlign(f: H, a: i32) -> i32;
    fn GdipSetStringFormatLineAlign(f: H, a: i32) -> i32;
    fn GdipSetStringFormatTrimming(f: H, a: i32) -> i32;
    fn GdipDrawString(g: H, s: *const u16, len: i32, font: H, r: &[f32; 4], f: H, b: H) -> i32;
    fn GdipScaleWorldTransform(g: H, x: f32, y: f32, order: i32) -> i32;
    fn GdipTranslateWorldTransform(g: H, x: f32, y: f32, order: i32) -> i32;
    fn GdipResetWorldTransform(g: H) -> i32;
    fn GdipSetClipPath(g: H, p: H, mode: i32) -> i32;
    fn GdipResetClip(g: H) -> i32;
    fn GdipLoadImageFromStream(s: H, i: &mut H) -> i32;
    fn GdipDrawImageRect(g: H, i: H, x: f32, y: f32, a: f32, b: f32) -> i32;
    fn GdipSetInterpolationMode(g: H, m: i32) -> i32;
}
pub struct Paint {
    token: H,
    bmp: H,
    prior: H,
    image: H,
    pub dc: H,
    pub buf: H,
    pub width: i32,
    pub height: i32,
    g: H,
    b: H,
    p: H,
    path: H,
    fmt: H,
    families: [H; 4],
    fonts: HashMap<(i32, usize), H>,
    img: H,
    stream: H,
    pub scale: f32,
}
impl Paint {
    pub unsafe fn new(scale: f32) -> Self {
        let mut token = 0;
        assert_eq!(GdiplusStartup(&mut token, &[1, 0, 0], 0), 0);
        let width = (460. * scale).ceil() as i32;
        let height = (444. * scale).ceil() as i32;
        let dc = CreateCompatibleDC(0);
        let mut buf = 0;
        let bmp = CreateDIBSection(
            dc,
            &[40, width, -height, 0x200001, 0, 0, 0, 0, 0, 0, 0],
            0,
            &mut buf,
            0,
            0,
        );
        assert_ne!(bmp, 0);
        let prior = SelectObject(dc, bmp);
        let (mut image, mut g, mut b, mut p, mut path, mut fmt) = (0, 0, 0, 0, 0, 0);
        assert_eq!(
            GdipCreateBitmapFromScan0(width, height, width * 4, 0xe200b, buf, &mut image),
            0
        );
        GdipGetImageGraphicsContext(image, &mut g);
        GdipSetSmoothingMode(g, 4);
        GdipSetTextRenderingHint(g, 4);
        GdipSetInterpolationMode(g, 7);
        GdipCreateSolidFill(0, &mut b);
        GdipCreatePen1(0, 1., 2, &mut p);
        GdipSetPenLineCap197819(p, 2, 2, 0);
        GdipCreatePath(0, &mut path);
        GdipCreateStringFormat(0x1000, 0, &mut fmt);
        GdipSetStringFormatLineAlign(fmt, 1);
        GdipSetStringFormatTrimming(fmt, 3);
        let mut families = [0; 4];
        for (i, s) in [
            "Segoe UI",
            "Segoe UI Semibold",
            "Segoe Fluent Icons",
            "Segoe UI Light",
        ]
        .iter()
        .enumerate()
        {
            if GdipCreateFontFamilyFromName(w(s).as_ptr(), 0, &mut families[i]) != 0 {
                if i == 2 {
                    GdipCreateFontFamilyFromName(
                        w("Segoe MDL2 Assets").as_ptr(),
                        0,
                        &mut families[i],
                    );
                } else {
                    families[i] = families[0]
                }
            }
        }
        Self {
            token,
            bmp,
            prior,
            image,
            dc,
            buf,
            width,
            height,
            g,
            b,
            p,
            path,
            fmt,
            families,
            fonts: HashMap::new(),
            img: 0,
            stream: 0,
            scale,
        }
    }
    pub fn start(&self, x: f32, y: f32) {
        unsafe {
            GdipResetClip(self.g);
            GdipResetWorldTransform(self.g);
            GdipGraphicsClear(self.g, 0);
            GdipScaleWorldTransform(self.g, self.scale, self.scale, 0);
            GdipTranslateWorldTransform(self.g, x, y, 0);
        }
    }
    pub fn move_by(&self, x: f32, y: f32) {
        unsafe {
            GdipTranslateWorldTransform(self.g, x, y, 0);
        }
    }
    fn pen(&self, c: u32, d: f32) {
        unsafe {
            GdipSetPenWidth(self.p, d);
            GdipSetPenColor(self.p, c);
        }
    }
    fn brush(&self, c: u32) {
        unsafe {
            GdipSetSolidFillColor(self.b, c);
        }
    }
    fn shape(&self, x: f32, y: f32, a: f32, b: f32, r: f32) {
        unsafe {
            let d = (2. * r).min(a).min(b).max(0.01);
            GdipResetPath(self.path);
            for (u, v, s) in [
                (x, y, 180.),
                (x + a - d, y, 270.),
                (x + a - d, y + b - d, 0.),
                (x, y + b - d, 90.),
            ] {
                GdipAddPathArc(self.path, u, v, d, d, s, 90.);
            }
            GdipClosePathFigure(self.path);
        }
    }
    pub fn fill(&self, x: f32, y: f32, a: f32, b: f32, r: f32, c: u32) {
        if a <= 0. || b <= 0. {
            return;
        }
        self.brush(c);
        unsafe {
            if r < 0.1 {
                GdipFillRectangle(self.g, self.b, x, y, a, b);
            } else {
                self.shape(x, y, a, b, r);
                GdipFillPath(self.g, self.b, self.path);
            }
        }
    }
    pub fn stroke(&self, x: f32, y: f32, a: f32, b: f32, r: f32, c: u32, d: f32) {
        self.pen(c, d);
        self.shape(x, y, a, b, r);
        unsafe {
            GdipDrawPath(self.g, self.p, self.path);
        }
    }
    pub fn clip(&self, x: f32, y: f32, a: f32, b: f32, r: f32) {
        self.shape(x, y, a, b, r);
        unsafe {
            GdipSetClipPath(self.g, self.path, 0);
        }
    }
    pub fn line(&self, x: f32, y: f32, a: f32, b: f32, c: u32, d: f32) {
        self.pen(c, d);
        unsafe {
            GdipDrawLine(self.g, self.p, x, y, a, b);
        }
    }
    pub fn arc(&self, x: f32, y: f32, r: f32, s: f32, d: f32, c: u32, t: f32) {
        self.pen(c, t);
        unsafe {
            GdipDrawArc(self.g, self.p, x - r, y - r, r * 2., r * 2., s, d);
        }
    }
    pub fn dot(&self, x: f32, y: f32, r: f32, c: u32) {
        self.fill(x - r, y - r, r * 2., r * 2., r, c)
    }
    pub fn text(
        &mut self,
        s: &str,
        x: f32,
        y: f32,
        width: f32,
        size: i32,
        f: usize,
        c: u32,
        align: i32,
    ) {
        unsafe {
            let mut font = *self.fonts.get(&(size, f)).unwrap_or(&0);
            if font == 0 {
                GdipCreateFont(self.families[f], size as f32, 0, 2, &mut font);
                self.fonts.insert((size, f), font);
            }
            self.brush(c);
            GdipSetStringFormatAlign(self.fmt, align);
            let h = size as f32 * 1.72;
            GdipDrawString(
                self.g,
                w(s).as_ptr(),
                -1,
                font,
                &[x - 2., y - h / 2., width + 4., h],
                self.fmt,
                self.b,
            );
        }
    }
    pub fn icon(&mut self, id: u32, x: f32, y: f32, size: i32, c: u32) {
        self.text(
            &char::from_u32(id).unwrap().to_string(),
            x - 17.,
            y,
            34.,
            size,
            2,
            c,
            1,
        )
    }
    pub fn set_image(&mut self, data: &[u8]) {
        unsafe {
            if self.img != 0 {
                GdipDisposeImage(self.img);
                self.img = 0
            }
            release(self.stream);
            self.stream = 0;
            if !data.is_empty() {
                self.stream = SHCreateMemStream(data.as_ptr(), data.len() as u32);
                if self.stream != 0 {
                    GdipLoadImageFromStream(self.stream, &mut self.img);
                }
            }
        }
    }
    pub fn cover(&self, x: f32, y: f32, a: f32, c: u32) {
        unsafe {
            self.shape(x, y, a, a, 11.);
            GdipSetClipPath(self.g, self.path, 1);
            if self.img != 0 {
                GdipDrawImageRect(self.g, self.img, x, y, a, a);
            } else {
                self.fill(x, y, a, a, 0., 0xff15313c);
                for i in 0..19 {
                    self.arc(
                        x + 0.32 * a,
                        y + 0.65 * a,
                        7. + i as f32 * 2.7,
                        0.,
                        360.,
                        (c & 0xffffff) | ((220 - i * 10) << 24),
                        1.2,
                    )
                }
                self.dot(x + 0.32 * a, y + 0.65 * a, 5., c);
                self.dot(x + 0.32 * a, y + 0.65 * a, 1.8, 0xff142830);
            }
            GdipResetClip(self.g);
        }
    }
    pub fn save(&self, path: &str, ww: i32, hh: i32) {
        let size = ww * hh * 4;
        let mut b = vec![0u8; 54];
        b[..2].copy_from_slice(b"BM");
        for (pos, v) in [
            (2, 54 + size),
            (10, 54),
            (14, 40),
            (18, ww),
            (22, hh),
            (26, 0x200001),
            (34, size),
        ] {
            b[pos..pos + 4].copy_from_slice(&v.to_le_bytes())
        }
        for y in (0..hh).rev() {
            unsafe {
                b.extend_from_slice(std::slice::from_raw_parts(
                    (self.buf as *const u8).add((y * self.width * 4) as usize),
                    ww as usize * 4,
                ))
            }
        }
        std::fs::write(path, b).unwrap()
    }
}

impl Drop for Paint {
    fn drop(&mut self) {
        unsafe {
            self.set_image(&[]);
            for &font in self.fonts.values() {
                GdipDeleteFont(font);
            }
            for i in 0..self.families.len() {
                if !self.families[..i].contains(&self.families[i]) {
                    GdipDeleteFontFamily(self.families[i]);
                }
            }
            GdipDeleteStringFormat(self.fmt);
            GdipDeletePath(self.path);
            GdipDeleteBrush(self.b);
            GdipDeletePen(self.p);
            GdipDeleteGraphics(self.g);
            GdipDisposeImage(self.image);
            SelectObject(self.dc, self.prior);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
            GdiplusShutdown(self.token);
        }
    }
}
