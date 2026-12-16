//! GDI+ draws into BGRA memory, not into the user's desktop.
use std::{ffi::c_void, ptr::*};
use windows_sys::Win32::UI::WindowsAndMessaging::*;
type P = *mut c_void;
#[repr(C)]
struct Startup {
    version: u32,
    callback: usize,
    thread: i32,
    codec: i32,
}
#[repr(C)]
struct Rect(f32, f32, f32, f32);
#[link(name = "gdiplus")]
extern "system" {
    fn GdiplusStartup(token: *mut usize, input: *const Startup, out: P) -> i32;
    fn GdipCreateBitmapFromScan0(
        w: i32,
        h: i32,
        pitch: i32,
        format: i32,
        pixels: P,
        image: *mut P,
    ) -> i32;
    fn GdipGetImageGraphicsContext(img: P, ctx: *mut P) -> i32;
    fn GdipDeleteGraphics(ctx: P) -> i32;
    fn GdipDisposeImage(img: P) -> i32;
    fn GdipCreateBitmapFromFile(path: *const u16, img: *mut P) -> i32;
    fn GdipCreateBitmapFromHICON(ico: HICON, img: *mut P) -> i32;
    fn GdipDrawImageRectI(ctx: P, img: P, x: i32, y: i32, w: i32, h: i32) -> i32;
    fn GdipSetSmoothingMode(ctx: P, mode: i32) -> i32;
    fn GdipSetTextRenderingHint(ctx: P, hint: i32) -> i32;
    fn GdipSetTextContrast(ctx: P, contrast: u32) -> i32;
    fn GdipStringFormatGetGenericTypographic(fmt: *mut P) -> i32;
    fn GdipSetStringFormatFlags(fmt: P, flags: i32) -> i32;
    fn GdipSetInterpolationMode(ctx: P, mode: i32) -> i32;
    fn GdipSetPixelOffsetMode(ctx: P, mode: i32) -> i32;
    fn GdipCreateSolidFill(argb: u32, brush: *mut P) -> i32;
    fn GdipDeleteBrush(b: P) -> i32;
    fn GdipCreatePath(mode: i32, path: *mut P) -> i32;
    fn GdipDeletePath(path: P) -> i32;
    fn GdipAddPathArcI(path: P, x: i32, y: i32, w: i32, h: i32, start: f32, sweep: f32) -> i32;
    fn GdipClosePathFigure(path: P) -> i32;
    fn GdipFillPath(ctx: P, b: P, path: P) -> i32;
    fn GdipFillRectangleI(ctx: P, b: P, x: i32, y: i32, w: i32, h: i32) -> i32;
    fn GdipCreateFontFamilyFromName(name: *const u16, collection: P, fam: *mut P) -> i32;
    fn GdipDeleteFontFamily(fam: P) -> i32;
    fn GdipCreateFont(fam: P, sz: f32, style: i32, unit: i32, font: *mut P) -> i32;
    fn GdipDeleteFont(font: P) -> i32;
    fn GdipCreateStringFormat(flags: i32, lang: u16, fmt: *mut P) -> i32;
    fn GdipSetStringFormatAlign(fmt: P, align: i32) -> i32;
    fn GdipSetStringFormatLineAlign(fmt: P, align: i32) -> i32;
    fn GdipSetStringFormatTrimming(fmt: P, mode: i32) -> i32;
    fn GdipDeleteStringFormat(fmt: P) -> i32;
    fn GdipDrawString(
        ctx: P,
        text: *const u16,
        len: i32,
        font: P,
        bounds: *const Rect,
        fmt: P,
        brush: P,
    ) -> i32;
}
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
pub fn start() {
    unsafe {
        let mut t = 0;
        assert_eq!(
            GdiplusStartup(
                &mut t,
                &Startup {
                    version: 1,
                    callback: 0,
                    thread: 0,
                    codec: 0
                },
                null_mut()
            ),
            0
        );
    }
}
pub fn alpha(rgb: u32, a: i32) -> u32 {
    rgb & 0xffffff | ((a.clamp(1, 255) as u32) << 24)
}
fn brush(rgb: u32) -> P {
    unsafe {
        let mut b = null_mut();
        GdipCreateSolidFill(
            if rgb <= 0xffffff {
                rgb | 0xff000000
            } else {
                rgb
            },
            &mut b,
        );
        b
    }
}
pub struct Image(P, #[allow(dead_code)] Vec<u32>);
impl Drop for Image {
    fn drop(&mut self) {
        unsafe {
            GdipDisposeImage(self.0);
        }
    }
}
impl Image {
    pub fn file(path: &str) -> Option<Self> {
        unsafe {
            let mut p = null_mut();
            (GdipCreateBitmapFromFile(wide(path).as_ptr(), &mut p) == 0).then(|| Self(p, vec![]))
        }
    }
    pub unsafe fn from_bitmap(bitmap: windows_sys::Win32::Graphics::Gdi::HBITMAP) -> Option<Self> {
        use std::mem::{size_of, zeroed};
        use windows_sys::Win32::Graphics::Gdi::*;
        let mut bmp: BITMAP = zeroed();
        let mut res = None;
        if !bitmap.is_null()
            && GetObjectW(
                bitmap,
                size_of::<BITMAP>() as _,
                (&mut bmp as *mut BITMAP).cast(),
            ) != 0
            && bmp.bmBitsPixel == 32
        {
            let (w, h) = (bmp.bmWidth, bmp.bmHeight);
            if (1..=512).contains(&w) && (1..=512).contains(&h) {
                let mut info: BITMAPINFO = zeroed();
                info.bmiHeader = BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as _,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    ..zeroed()
                };
                let dc = CreateCompatibleDC(null_mut());
                let mut px = vec![0u32; (w * h) as usize];
                let ok = GetDIBits(
                    dc,
                    bitmap,
                    0,
                    h as _,
                    px.as_mut_ptr().cast(),
                    &mut info,
                    DIB_RGB_COLORS,
                );
                DeleteDC(dc);
                if ok == h && px.iter().any(|p| p >> 24 > 0) {
                    let mut p = null_mut();
                    if GdipCreateBitmapFromScan0(
                        w,
                        h,
                        w * 4,
                        0xe200b,
                        px.as_mut_ptr().cast(),
                        &mut p,
                    ) == 0
                    {
                        res = Some(Self(p, px));
                    }
                }
            }
        }

        res
    }
    pub unsafe fn icon(h: HICON) -> Option<Self> {
        if h.is_null() {
            return None;
        }
        use std::mem::zeroed;
        use windows_sys::Win32::Graphics::Gdi::*;
        let mut icon: ICONINFO = zeroed();
        if GetIconInfo(h, &mut icon) != 0 {
            let res = Self::from_bitmap(icon.hbmColor);
            DeleteObject(icon.hbmMask);
            DeleteObject(icon.hbmColor);
            if res.is_some() {
                return res;
            }
        }
        let mut p = null_mut();
        (GdipCreateBitmapFromHICON(h, &mut p) == 0).then(|| Self(p, vec![]))
    }
}
#[derive(PartialEq, Eq)]
struct Label {
    text: String,
    w: i32,
    h: i32,
    size: i32,
    color: u32,
    align: i32,
    strong: bool,
}
// Drop native GDI+ images with the UI state, before Windows starts detaching DLLs.
#[derive(Default)]
pub struct LabelCache(std::cell::RefCell<std::collections::VecDeque<(Label, Canvas)>>);
impl LabelCache {
    fn with_borrow_mut<T>(
        &self,
        f: impl FnOnce(&mut std::collections::VecDeque<(Label, Canvas)>) -> T,
    ) -> T {
        f(&mut self.0.borrow_mut())
    }
}
#[derive(Clone, Copy)]
pub struct Knob {
    pub x: i32,
    pub y: i32,
    pub r: i32,
    pub color: u32,
    pub toggle: bool,
}

pub struct Canvas {
    pub classic_style: std::cell::Cell<bool>,
    pub knobs: std::cell::RefCell<Vec<Knob>>,
    pub dock: std::cell::Cell<crate::ui::DockMotion>,
    pub lenses: std::cell::RefCell<Vec<[i32; 5]>>,
    pub labels: std::cell::OnceCell<std::rc::Rc<LabelCache>>,
    pub private_from: std::cell::Cell<i32>,
    pub w: i32,
    pub h: i32,
    pub data: Vec<u32>,
    g: P,
    img: P,
}
impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            GdipDeleteGraphics(self.g);
            GdipDisposeImage(self.img);
        }
    }
}
impl Canvas {
    pub fn new(w: i32, h: i32) -> Self {
        unsafe {
            let mut data = vec![0; (w * h) as usize];
            let (mut g, mut img) = (null_mut(), null_mut());
            assert_eq!(
                GdipCreateBitmapFromScan0(w, h, w * 4, 0xe200b, data.as_mut_ptr().cast(), &mut img),
                0
            );
            assert_eq!(GdipGetImageGraphicsContext(img, &mut g), 0);
            GdipSetSmoothingMode(g, 4);
            GdipSetTextRenderingHint(g, 4);
            GdipSetInterpolationMode(g, 7);
            GdipSetPixelOffsetMode(g, 4);
            Self {
                w,
                h,
                data,
                g,
                img,
                labels: std::cell::OnceCell::new(),
                classic_style: Default::default(),
                knobs: Default::default(),
                dock: Default::default(),
                lenses: Default::default(),
                private_from: std::cell::Cell::new(i32::MAX),
            }
        }
    }
    pub fn rect(&self, x: i32, y: i32, w: i32, h: i32, r: i32, color: u32) {
        if w <= 0 || h <= 0 {
            return;
        }
        unsafe {
            self.fill_round([x, y, w, h], r, brush(color));
        }
    }
    unsafe fn fill_round(&self, [x, y, w, h]: [i32; 4], r: i32, b: P) {
        unsafe {
            let d = (2 * r).min(w).min(h);
            if d <= 0 {
                GdipFillRectangleI(self.g, b, x, y, w, h);
            } else {
                let mut p = null_mut();
                GdipCreatePath(0, &mut p);
                for (a, b, angle) in [
                    (x, y, 180.),
                    (x + w - d, y, 270.),
                    (x + w - d, y + h - d, 0.),
                    (x, y + h - d, 90.),
                ] {
                    GdipAddPathArcI(p, a, b, d, d, angle, 90.);
                }
                GdipClosePathFigure(p);
                GdipFillPath(self.g, b, p);
                GdipDeletePath(p);
            }
            GdipDeleteBrush(b);
        }
    }
    pub fn image(&self, img: &Image, x: i32, y: i32, w: i32, h: i32) {
        unsafe {
            GdipDrawImageRectI(self.g, img.0, x, y, w, h);
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn txt(&self, s: &str, x: i32, y: i32, w: i32, h: i32, sz: i32, c: u32, align: i32) {
        self.type_run(s, [x, y, w, h], sz, c, align, false, false)
    }
    pub fn bold(&self, s: &str, rect: [i32; 4], size: i32, c: u32, align: i32) {
        self.type_run(s, rect, size, c, align, true, false)
    }
    pub fn paragraph(&self, s: &str, rect: [i32; 4], c: u32) {
        self.type_run(s, rect, 14, c, 0, false, true)
    }
    #[allow(clippy::too_many_arguments)]
    fn type_run(
        &self,
        s: &str,
        [x, y, w, h]: [i32; 4],
        sz: i32,
        c: u32,
        align: i32,
        bold: bool,
        wrap: bool,
    ) {
        if w < 1 || s.is_empty() {
            return;
        }
        let classic = self.labels.get().is_some() && (sz > 0 || self.classic_style.get()) && !wrap;
        let size = if classic && sz > 0 && sz < 19 {
            sz + 1
        } else {
            sz
        };
        // Keep private notifications and the user's search query out of the label cache.
        let cache = classic && y < self.private_from.get() && y != 25;
        let label = Label {
            text: if cache { s.into() } else { String::new() },
            w,
            h,
            size,
            color: c,
            align,
            strong: bold,
        };
        if cache
            && self.labels.get().unwrap().with_borrow_mut(|entries| {
                let Some(i) = entries.iter().position(|(key, _)| key == &label) else {
                    return false;
                };
                let pair = entries.remove(i).unwrap();
                self.blit(&pair.1, x, y);
                entries.push_front(pair);
                true
            })
        {
            return;
        }
        let scale = if classic { 3 } else { 1 };
        let large = classic.then(|| Self::new(w * scale, h * scale));
        let target = large.as_ref().unwrap_or(self);
        let name = if sz < 0 {
            "Segoe Fluent Icons"
        } else if bold {
            "Segoe UI Semibold"
        } else if sz > 30 {
            if sz == 76 {
                "Times New Roman"
            } else {
                "Georgia"
            }
        } else if sz >= 16 {
            "Segoe UI Semibold"
        } else {
            "Segoe UI"
        };
        unsafe {
            let (mut fam, mut font, mut fmt) = (null_mut(), null_mut(), null_mut());
            if GdipCreateFontFamilyFromName(wide(name).as_ptr(), null_mut(), &mut fam) != 0 {
                return;
            }
            GdipCreateFont(fam, (size.abs() * scale) as f32, 0, 2, &mut font);
            if classic {
                GdipSetTextRenderingHint(target.g, 3);
                GdipSetTextContrast(target.g, 1);
                GdipStringFormatGetGenericTypographic(&mut fmt);
                GdipSetStringFormatFlags(fmt, 4096);
            } else {
                GdipCreateStringFormat(if wrap { 8192 } else { 4096 }, 0, &mut fmt);
            }
            GdipSetStringFormatAlign(fmt, align);
            GdipSetStringFormatLineAlign(fmt, i32::from(!wrap));
            GdipSetStringFormatTrimming(fmt, 3);
            let b = brush(c);
            let text = wide(s);
            GdipDrawString(
                target.g,
                text.as_ptr(),
                text.len() as i32 - 1,
                font,
                &Rect(
                    if classic { 0. } else { x as _ },
                    if classic { 0. } else { y as _ },
                    (w * scale) as _,
                    (h * scale) as _,
                ),
                fmt,
                b,
            );
            GdipDeleteBrush(b);
            GdipDeleteStringFormat(fmt);
            GdipDeleteFont(font);
            GdipDeleteFontFamily(fam);
        }
        if let Some(large) = large {
            let small = large.scale(w, h);
            self.blit(&small, x, y);
            if cache {
                self.labels.get().unwrap().with_borrow_mut(|entries| {
                    let mut pixels = entries
                        .iter()
                        .map(|(_, image)| image.data.len())
                        .sum::<usize>()
                        + small.data.len();
                    while entries.len() >= 96 || pixels > 512 * 1024 {
                        let Some((_, image)) = entries.pop_back() else {
                            return;
                        };
                        pixels -= image.data.len();
                    }
                    entries.push_front((label, small))
                })
            }
        }
    }
}
impl Canvas {
    pub fn scale(&self, w: i32, h: i32) -> Self {
        let b = Self::new(w, h);
        for &k in self.knobs.borrow().iter() {
            b.knobs.borrow_mut().push(Knob {
                x: k.x * w / self.w,
                y: k.y * h / self.h,
                r: (k.r * w / self.w).min(k.r * h / self.h).max(1),
                ..k
            });
        }
        for &[x, y, cw, ch, r] in self.lenses.borrow().iter() {
            b.lenses.borrow_mut().push([
                x * w / self.w,
                y * h / self.h,
                cw * w / self.w,
                ch * h / self.h,
                (r * w / self.w).min(r * h / self.h),
            ]);
        }
        unsafe {
            GdipDrawImageRectI(b.g, self.img, 0, 0, w, h);
        }
        b
    }
}

#[link(name = "shlwapi")]
extern "system" {
    fn SHCreateMemStream(bytes: *const u8, len: u32) -> P;
}
#[link(name = "gdiplus")]
extern "system" {
    fn GdipLoadImageFromStream(s: P, img: *mut P) -> i32;
}
impl Image {
    pub fn album(data: &[u8]) -> Option<Self> {
        Self::thumbnail_bytes(data, 148)
    }
    pub fn bitmap_width(&self) -> i32 {
        let mut width = 0;
        unsafe {
            GdipGetImageWidth(self.0, &mut width);
        }
        width as i32
    }
    pub fn thumbnail_bytes(data: &[u8], side: i32) -> Option<Self> {
        if data.is_empty() {
            return None;
        }
        unsafe {
            use windows::core::{IUnknown, Interface};
            let s = SHCreateMemStream(data.as_ptr(), data.len() as _);
            if s.is_null() {
                return None;
            }
            let _stream = IUnknown::from_raw(s);
            let mut p = null_mut();
            if GdipLoadImageFromStream(s, &mut p) != 0 {
                return None;
            }
            let raw = Self(p, vec![]);
            let c = Canvas::new(side, side);
            c.image(&raw, 0, 0, side, side);
            let mut owned = c.data.clone();
            let mut image = null_mut();
            if GdipCreateBitmapFromScan0(
                side,
                side,
                side * 4,
                0xe200b,
                owned.as_mut_ptr().cast(),
                &mut image,
            ) == 0
            {
                Some(Self(image, owned))
            } else {
                None
            }
        }
    }
}
impl Image {
    pub fn accent(&self) -> Option<u32> {
        let mut best = 0;
        let mut result = None;
        for v in self.1.iter().step_by(49) {
            let [b, g, r, a] = v.to_le_bytes();
            if a < 225 {
                continue;
            }
            let lo = r.min(b).min(g);
            let hi = r.max(b).max(g);
            let weight = (hi - lo) as u16 * hi as u16;
            if weight > best && hi > 110 {
                best = weight;
                let brighten = |v: u8| v as u32 * 2 / 3 + 85;
                result = Some((brighten(r) << 16) | (brighten(g) << 8) | brighten(b));
            }
        }
        result
    }
}

impl Canvas {
    pub fn export(&self, k: &str) -> std::io::Result<()> {
        use std::io::Write;
        std::fs::create_dir_all("target/views")?;
        let mut f =
            std::io::BufWriter::new(std::fs::File::create(format!("target/views/{k}.bmp"))?);
        f.write_all(b"BM")?;
        for field in [
            54 + self.w * self.h * 4,
            0,
            54,
            40,
            self.w,
            -self.h,
            32 * 65536 + 1,
            0,
            self.w * self.h * 4,
            0,
            0,
            0,
            0,
        ] {
            f.write_all(&field.to_le_bytes())?
        }
        for px in &self.data {
            let [b, g, r, a] = px.to_le_bytes();
            let bg = ((255 - a) as u16 * 30 / 255) as u8;
            f.write_all(&[
                b.saturating_add(bg),
                g.saturating_add(bg),
                r.saturating_add(bg),
                255,
            ])?;
        }
        f.flush()
    }
}
#[link(name = "gdiplus")]
extern "system" {
    fn GdipGetImageWidth(img: P, w: *mut u32) -> i32;
    fn GdipGetImageHeight(img: P, h: *mut u32) -> i32;
}
impl Image {
    pub fn fit(&self, c: &Canvas, x: i32, y: i32, w: i32, h: i32) {
        unsafe {
            let (mut width, mut height) = (0, 0);
            GdipGetImageWidth(self.0, &mut width);
            GdipGetImageHeight(self.0, &mut height);
            if width == 0 || height == 0 {
                return;
            }
            let scale = (w as f32 / width as f32).min(h as f32 / height as f32);
            let (a, b) = (
                (width as f32 * scale) as i32,
                (height as f32 * scale) as i32,
            );
            c.image(self, x + (w - a) / 2, y + (h - b) / 2, a, b);
        }
    }
}
impl Canvas {
    pub fn blit(&self, img: &Canvas, x: i32, y: i32) {
        unsafe {
            GdipDrawImageRectI(self.g, img.img, x, y, img.w, img.h);
        }
    }
}

#[link(name = "gdiplus")]
extern "system" {
    fn GdipCreatePen1(rgb: u32, width: f32, unit: i32, p: *mut P) -> i32;
    fn GdipDeletePen(p: P) -> i32;
    fn GdipDrawArc(g: P, p: P, x: f32, y: f32, w: f32, h: f32, start: f32, len: f32) -> i32;
    fn GdipDrawLine(g: P, p: P, x: f32, y: f32, u: f32, v: f32) -> i32;
    fn GdipFillPolygon(g: P, b: P, pts: *const [f32; 2], n: i32, mode: i32) -> i32;
    fn GdipSetClipPath(g: P, p: P, op: i32) -> i32;
    fn GdipResetClip(g: P) -> i32;
    fn GdipCreateBitmapFromHBITMAP(h: P, palette: P, img: *mut P) -> i32;
}
impl Canvas {
    pub fn magnifier(&self, x: i32, y: i32, scale: f32, c: u32) {
        let (x, y) = (x as f32, y as f32);
        unsafe {
            let mut pen = null_mut();
            GdipCreatePen1(c | 0xff000000, 1.65 * scale, 2, &mut pen);
            GdipDrawArc(
                self.g,
                pen,
                x - 8.25 * scale,
                y - 8.25 * scale,
                13. * scale,
                13. * scale,
                0.,
                360.,
            );
            GdipDeletePen(pen);
        }
        self.line(
            [x + 3. * scale, y + 3. * scale],
            [x + 8.5 * scale, y + 8.5 * scale],
            1.65 * scale,
            c,
        );
    }
    pub fn arc(&self, x: i32, y: i32, r: i32, progress: f32, c: u32) {
        unsafe {
            let mut p = null_mut();
            GdipCreatePen1(c | 0xff000000, 3., 2, &mut p);
            GdipDrawArc(
                self.g,
                p,
                (x - r) as _,
                (y - r) as _,
                (r * 2) as _,
                (r * 2) as _,
                -90.,
                360. * progress,
            );
            GdipDeletePen(p);
        }
    }
    pub fn line(&self, a: [f32; 2], b: [f32; 2], width: f32, c: u32) {
        unsafe {
            let mut p = null_mut();
            GdipCreatePen1(
                if c <= 0xffffff { c | 0xff000000 } else { c },
                width,
                2,
                &mut p,
            );
            GdipDrawLine(self.g, p, a[0], a[1], b[0], b[1]);
            GdipDeletePen(p);
        }
    }
    pub fn poly(&self, points: &[[f32; 2]], c: u32) {
        unsafe {
            let b = brush(c);
            GdipFillPolygon(self.g, b, points.as_ptr(), points.len() as i32, 0);
            GdipDeleteBrush(b);
        }
    }
    pub fn flower(&self, x: i32, y: i32, r: i32, c: u32) {
        for i in 0..5 {
            let a = i as f32 * std::f32::consts::TAU / 5.;
            let (sin, cos) = a.sin_cos();
            let pts = [
                [0.0, 0.2],
                [-0.27, 0.27],
                [-0.42, 0.58],
                [-0.36, 0.87],
                [-0.15, 1.0],
                [0., 0.82],
                [0.15, 1.0],
                [0.36, 0.87],
                [0.42, 0.58],
                [0.27, 0.27],
            ]
            .map(|[u, v]| {
                [
                    x as f32 + r as f32 * (u * cos + v * sin),
                    y as f32 + r as f32 * (u * sin - v * cos),
                ]
            });
            self.poly(&pts, c)
        }
    }
    pub fn transport(&self, x: i32, y: i32, id: &str, playing: bool, r: i32, c: u32) {
        if id == "play" && playing {
            for offset in [-1, 1] {
                self.rect(x + offset * (r / 2) - 2, y - r, 4, 2 * r, 2, c)
            }
        } else {
            let dir = if id == "prev" { -1 } else { 1 };
            let cx = x - if id == "play" { 0 } else { dir * r / 4 };
            let tri = [
                [cx - dir * (r * 2 / 3), y - r],
                [cx + dir * r, y],
                [cx - dir * (r * 2 / 3), y + r],
            ]
            .map(|[a, b]| [a as f32, b as f32]);
            self.poly(&tri, c);
            if id != "play" {
                self.rect(x + dir * r - 1, y - r, 2, r * 2, 1, c)
            }
        }
    }
    pub fn cover(&self, img: &Image, [x, y, w, h]: [i32; 4], radius: i32) {
        unsafe {
            let (mut iw, mut ih) = (0, 0);
            GdipGetImageWidth(img.0, &mut iw);
            GdipGetImageHeight(img.0, &mut ih);
            if iw == 0 || ih == 0 {
                return;
            }
            let mut path = null_mut();
            GdipCreatePath(0, &mut path);
            let d = (radius * 2).max(1);
            for (a, b, angle) in [
                (x, y, 180.),
                (x + w - d, y, 270.),
                (x + w - d, y + h - d, 0.),
                (x, y + h - d, 90.),
            ] {
                GdipAddPathArcI(path, a, b, d, d, angle, 90.);
            }
            GdipClosePathFigure(path);
            GdipSetClipPath(self.g, path, 0);
            let scale = (w as f32 / iw as f32).max(h as f32 / ih as f32);
            let (a, b) = (
                (scale * iw as f32).ceil() as i32,
                (scale * ih as f32).ceil() as i32,
            );
            self.image(img, x + (w - a) / 2, y + (h - b) / 2, a, b);
            GdipResetClip(self.g);
            GdipDeletePath(path);
        }
    }
}
impl Image {
    pub fn thumbnail(path: &str) -> Option<Self> {
        use windows::{
            core::PCWSTR,
            Win32::{
                Foundation::SIZE,
                UI::Shell::{
                    IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_THUMBNAILONLY,
                },
            },
        };
        unsafe {
            let source: IShellItemImageFactory =
                SHCreateItemFromParsingName(PCWSTR(wide(path).as_ptr()), None).ok()?;
            let bitmap = source
                .GetImage(SIZE { cx: 720, cy: 405 }, SIIGBF_THUMBNAILONLY)
                .ok()?;
            let mut img = null_mut();
            let ok = GdipCreateBitmapFromHBITMAP(bitmap.0, null_mut(), &mut img);
            windows_sys::Win32::Graphics::Gdi::DeleteObject(bitmap.0);
            (ok == 0).then(|| Self(img, vec![]))
        }
    }
}

#[link(name = "gdiplus")]
extern "system" {
    fn GdipMeasureString(
        g: P,
        text: *const u16,
        len: i32,
        font: P,
        rect: *const Rect,
        fmt: P,
        out: *mut Rect,
        fitted: *mut i32,
        lines: *mut i32,
    ) -> i32;
}
impl Canvas {
    pub fn text_width(&self, text: &str, px: i32) -> i32 {
        if text.is_empty() {
            return 0;
        }
        unsafe {
            let (mut fam, mut font, mut fmt) = (null_mut(), null_mut(), null_mut());
            if GdipCreateFontFamilyFromName(wide("Segoe UI").as_ptr(), null_mut(), &mut fam) != 0 {
                return 0;
            }
            GdipCreateFont(fam, (px * 3) as _, 0, 2, &mut font);
            GdipStringFormatGetGenericTypographic(&mut fmt);
            GdipSetStringFormatFlags(fmt, 4096 | 2048);
            let mut bounds = Rect(0., 0., 0., 0.);
            let text = wide(text);
            GdipMeasureString(
                self.g,
                text.as_ptr(),
                text.len() as i32 - 1,
                font,
                &Rect(0., 0., 20000., 160.),
                fmt,
                &mut bounds,
                null_mut(),
                null_mut(),
            );
            GdipDeleteStringFormat(fmt);
            GdipDeleteFont(font);
            GdipDeleteFontFamily(fam);
            (bounds.2 / 3.).round() as i32
        }
    }
}
