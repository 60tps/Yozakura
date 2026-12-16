//! Refraction of a visible window's local backdrop. Only enabled after local opt-in.
//! No pixel data leaves the worker except the tinted, optically filtered surface.
mod material;
use crate::{config::Config, ui};
pub use material::{reveal, Pulse, Touch};
use std::{
    mem::*,
    ptr::*,
    sync::{
        mpsc::{self, Sender},
        Arc, Mutex, OnceLock,
    },
    time::Duration,
};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};
pub const FRAME: u32 = WM_APP + 25;
// Only defer dismissal of transient menus while the snipping overlay opens.
thread_local! {
    static SHOT:std::cell::Cell<Option<std::time::Instant>>=const{std::cell::Cell::new(None)};
}
pub fn taking_shot() -> bool {
    SHOT.get().is_some()
}
pub fn begin_shot() {
    SHOT.set(Some(std::time::Instant::now()));
}
pub fn tick_shot() {
    if SHOT
        .get()
        .is_some_and(|at| at.elapsed() >= Duration::from_secs(3))
    {
        SHOT.set(None);
    }
}
pub fn enabled() -> bool {
    static CONSENT: OnceLock<bool> = OnceLock::new();
    *CONSENT.get_or_init(|| {
        !cfg!(test) && crate::config::local("Yozakura-Rust/local-glass.enabled").is_file()
    })
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Profile {
    pub bounds: [i32; 4],
    dock: bool,
    radius: i32,
    blur: i32,
    lens: i32,
    shine: i32,
    density: i32,
    saturation: i32,
    wash: i32,
    base: u32,
    light: u32,
    tint: u32,
}
impl Profile {
    pub fn from(c: &Config, k: &str, bounds: [i32; 4]) -> Self {
        let opacity = c.n("opacity", 76);
        let density = match k {
            "bar" => c.n("dockTint", 0),
            "hud" => c.n("shade", 0),
            _ => opacity,
        };
        Self {
            bounds,
            dock: k == "bar" && (72..=104).contains(&bounds[3]),
            radius: {
                let r = ui::radius(k, c);
                // Optical shoulders ease into the face without changing layout.
                r + (r * 2 / 3).min(12)
            },
            blur: c.n("blur", 19).clamp(0, 36) * if k == "overflow" { 3 } else { 4 } / 4,
            lens: c.n("lens", 34).clamp(0, 100),
            shine: c.n("shine", 28).clamp(0, 85),
            density: density.clamp(0, 100),
            saturation: c.n("glassSaturation", 62).clamp(0, 100),
            wash: c.n("glassWash", 50).clamp(0, 100),
            base: c.c(ui::key(k).0),
            light: c.c("GlassLight"),
            tint: if c.s("GlassTint").is_empty() {
                neutral(c.c(ui::key(k).0))
            } else {
                c.c("GlassTint")
            },
        }
    }
}
#[test]
#[ignore = "render live shell icons on a synthetic backdrop only"]
fn tray_preview() {
    use crate::{
        paint::Canvas,
        ui::{dims, draw_layer, State},
    };
    unsafe {
        windows::Win32::System::Com::CoInitializeEx(
            None,
            windows::Win32::System::Com::COINIT_MULTITHREADED,
        )
        .ok()
        .unwrap()
    }
    crate::paint::start();
    let mut s = State::new(true, (1024, 768));
    s.cfg.set("glass", true);
    s.update_catalog(unsafe { crate::shell::catalog() });
    s.update_overflow(crate::overflow::list());
    assert!(!s.overflow.is_empty());
    s.live.song.title = "Midnight".into();
    s.live.song.artist = "Sample".into();
    s.live.song.pos = 75;
    s.live.song.len = 207;
    s.live.volume = 65;
    if std::env::var_os("YOZA_NAV_CHECK").is_some() {
        s.cfg.set("settings", true);
        for name in crate::ui::NAV {
            s.panel = name.into();
            let (w, h) = dims(name, &s);
            let g = Canvas::new(w, h);
            assert!(crate::ui::glass(name, &s.cfg));
            draw_layer(&g, &s, name, (-1, -1), true);
            assert!(!g.lenses.borrow().is_empty(), "{name}");
            let p = Profile::from(&s.cfg, name, [0, 0, w, h]);
            let mut out = vec![0; g.data.len()];
            let mut previous = None;
            for color in [0x142558, 0x563320] {
                let pixels = refract(p, &vec![color; out.len()]);
                Lens::paint_frame(p, &pixels, &g, &mut out, (-1, -1), Pulse::default());
                if let Some(ref before) = previous {
                    let changed = out.iter().zip(before).filter(|(a, b)| a != b).count();
                    assert!(changed > out.len() / 2, "{name}: {changed}");
                }
                previous = Some(out.clone());
            }
        }
        return;
    }
    for (name, expanded) in [
        ("overflow", false),
        ("bar", false),
        ("island", false),
        ("island", true),
        ("start", false),
        ("quick", false),
        ("Liquid Glass", false),
        ("Media", false),
    ] {
        s.expanded = expanded;
        s.panel = name.into();
        let (w, h) = dims(name, &s);
        if name == "start" || name == "bar" {
            s.load_icons();
        }
        let scene = Canvas::new(w + 32, h + 32);
        crate::optics_check::pattern(&scene, 0);
        if let Ok(doc) = std::env::var("YOZA_PAGE") {
            let (bg, fg) = if doc == "light" {
                (0xfaf8f6, 0x211d20)
            } else {
                (0x19181a, 0xf5f2ef)
            };
            scene.rect(0, 0, w + 32, h + 32, 0, bg);
            for j in 0..(h + 48) / 24 {
                let line = if j % 4 == 0 {
                    "Reading list    •    Monday, 12 January"
                } else {
                    "Open the calendar and see the next meeting in the notification area."
                };
                scene.txt(line, 9, j * 24, w + 18, 24, 16, fg, 0);
            }
        }
        let raw: Vec<_> = scene
            .data
            .chunks((w + 32) as usize)
            .skip(16)
            .take(h as usize)
            .flat_map(|row| row[16..16 + w as usize].iter().copied())
            .collect();
        let ink = Canvas::new(w, h);
        if name == "bar" {
            ink.dock.set(crate::ui::DockMotion {
                x: 244.,
                amount: 1.,
            });
        }
        let hits = draw_layer(&ink, &s, name, (-1, -1), true);
        if name == "overflow" {
            assert_eq!(
                hits.iter()
                    .filter(|v| v.action.starts_with("tray-item:"))
                    .count(),
                s.overflow.len().min(30)
            );
        }
        let mut out = Canvas::new(w, h);
        let p = Profile::from(&s.cfg, name, [0, 0, w, h]);
        Lens::paint_frame(
            p,
            &refract(p, &raw),
            &ink,
            &mut out.data,
            (-1, -1),
            Pulse::default(),
        );
        scene.blit(&out, 16, 16);
        let suffix = if expanded { "-open" } else { "" };
        scene.export(&format!("prism-{name}{suffix}")).unwrap();
    }
}

#[test]
#[ignore = "settings preview and rendering timings on a synthetic document"]
fn settings_preview() {
    use crate::{
        paint::Canvas,
        ui::{draw_panel, State},
    };
    crate::paint::start();
    let mut s = State::new(true, (1920, 1080));
    let (w, h) = (892, 622);
    let scene = Canvas::new(w, h);
    scene.rect(0, 0, w, h, 0, 0x19181a);
    for y in (10..600).step_by(32) {
        scene.txt("Yozakura    Reading list    •    Monday, 12 January    Open the calendar and see the next meeting in the notification area.",9,y,w,26,16,0xffffff,0);
    }
    scene.rect(640, 92, 265, 80, 20, 0x245798);
    s.cfg.set("settings", true);
    for glass in [true, false] {
        s.cfg.set("glass", glass);
        for name in ["Liquid Glass", "Media"] {
            s.panel = name.into();
            let mut ink = Canvas::new(w, h);
            draw_panel(&mut ink, &s, name, (-1, -1), glass);
            let mut out = Canvas::new(w, h);
            if glass {
                let p = Profile::from(&s.cfg, name, [0, 0, w, h]);
                let start = std::time::Instant::now();
                for _ in 0..15 {
                    let bg = refract(p, std::hint::black_box(&scene.data));
                    Lens::paint_frame(p, &bg, &ink, &mut out.data, (-1, -1), Pulse::default());
                    std::hint::black_box(&out.data);
                }
                println!("{name} per frame {:?}", start.elapsed() / 15);
            } else {
                out = ink;
            }
            out.export(&format!("settings-{glass}-{name}")).unwrap();
        }
    }
}
#[test]
#[ignore = "render synthetic glass preview frames only"]
fn motion_preview() {
    use crate::{
        paint::Canvas,
        ui::{draw_layer, State},
    };
    crate::paint::start();
    let mut s = State::new(true, (1920, 1080));
    s.cfg.lang = 0;
    for (key, v) in [
        ("opacity", 75),
        ("blur", 19),
        ("shine", 28),
        ("lens", 34),
        ("curve", 16),
    ] {
        s.cfg.set(key, v)
    }
    s.cfg.set("glass", true);
    s.panel = "quick".into();
    s.live.song.title = "Midnight".into();
    s.live.song.artist = "Sample".into();
    s.live.song.len = 241;
    s.live.song.pos = 87;
    s.live.song.playing = true;
    s.live.volume = 67;
    s.light = 70;
    s.radio = [Some(true), Some(false)];
    let p = Profile::from(&s.cfg, "quick", [0, 0, 398, 486]);

    let prefix = std::env::var("YOZA_FRAME").unwrap_or("test".into());
    let count = std::env::var("YOZA_COUNT")
        .ok()
        .and_then(|n| n.parse::<i32>().ok())
        .unwrap_or(1)
        .clamp(1, 240);
    assert!(prefix
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-'));
    let mut elapsed = 0;
    for i in 0..count {
        let t = i as f32 / count as f32 * std::f32::consts::TAU;
        let (sx, sy) = t.sin_cos();
        let mut scene = Canvas::new(486, 574);
        for (j, pixel) in scene.data.iter_mut().enumerate() {
            let x = (j % 486) as f32;
            let y = (j / 486) as f32;
            let peak = |cx: f32, cy: f32, size: f32| {
                (1. - ((x - cx).powi(2) + (y - cy).powi(2)) / size.powi(2))
                    .clamp(0., 1.)
                    .powi(2)
            };
            let mut hue = mix(
                0x090d20,
                0x5577c8,
                (peak(345. + sx * 150., 95. + sy * 85., 360.) * 256.) as u32,
            );
            hue = mix(
                hue,
                0xe56496,
                (peak(50. + sx * 90., 315. + sy * 68., 285.) * 256.) as u32,
            );
            hue = mix(
                hue,
                0x4a2d8e,
                (peak(361. - sx * 85., 550., 340.) * 256.) as u32,
            );
            let dist = ((x - 345. - sx * 125.).powi(2) + (y - 45. - sy * 100.).powi(2)).sqrt();
            let ribbon = (1. - (dist - 315.).abs() / 45.).clamp(0., 1.);
            hue = mix(hue, 0xfea491, (ribbon * ribbon * 220.) as u32);
            hue = mix(
                hue,
                0xffe6db,
                ((1. - (dist - 315.).abs() / 4.).clamp(0., 1.) * 255.) as u32,
            );
            let d = ((x - 30. - sy * 80.).powi(2) + (y - 30. - sx * 100.).powi(2)).sqrt();
            hue = mix(
                hue,
                0x92d8ff,
                ((1. - (d - 230.).abs() / 22.).clamp(0., 1.).powi(2) * 226.) as u32,
            );
            *pixel = 0xff000000 | hue
        }
        let raw: Vec<_> = scene
            .data
            .chunks(486)
            .skip(44)
            .take(486)
            .flat_map(|row| row[44..442].iter().copied())
            .collect();
        let ink = Canvas::new(398, 486);
        let hot = ((190. + sx * 165.) as i32, (183. - sy * 170.) as i32);
        let hot = match i {
            16..=38 => (265, 226),
            42..=61 => (255, 297),
            67..=86 => (60, 117),
            _ => hot,
        };
        draw_layer(&ink, &s, "quick", hot, true);
        let mut output = Canvas::new(398, 486);
        let begin = std::time::Instant::now();
        let pixels = refract(p, &raw);
        let mut touch = Touch::default();
        touch.drag(hot.0, hot.1);
        let pulse = [(16, 27), (42, 50), (67, 75)]
            .into_iter()
            .find(|&(start, up)| i >= start && i < up + 12)
            .map(|(start, up)| {
                touch
                    .evaluate(
                        (i - start) as f32 / 30.,
                        (i >= up).then_some((i - up) as f32 / 30.),
                    )
                    .0
            })
            .unwrap_or_default();
        Lens::paint_frame(p, &pixels, &ink, &mut output.data, hot, pulse);
        elapsed += begin.elapsed().as_micros();
        scene.blit(&output, 44, 44);
        scene.export(&format!("{prefix}-{i:03}")).unwrap()
    }
    println!("Average {} us/frame", elapsed / count as u128);
}

#[derive(Default)]
pub struct IslandMotion {
    pub value: f32,
    pub fade_on_fold: bool,
    velocity: f32,
}
impl IslandMotion {
    pub fn step(&mut self, open: bool, dt: f32, speed: i32) {
        let target = if open { 1. } else { 0. };
        if speed <= 0 || self.value == target {
            self.value = target;
            self.velocity = 0.;
            return;
        }
        // Exact solution of a critically damped spring, including reversals.
        let rate = if open { 2450. } else { 2900. } / speed.min(180) as f32;
        let dt = dt.min(0.032);
        let delta = self.value - target;
        let b = self.velocity + rate * delta;
        let decay = (-rate * dt).exp();
        self.value = (target + (delta + b * dt) * decay).clamp(0., 1.);
        self.velocity = (self.velocity - b * rate * dt) * decay;
        if (self.value - target).abs() < 0.003 {
            self.value = target;
            self.velocity = 0.;
        }
    }
}
pub fn island_bounds(w: i32, h: i32, t: f32) -> (i32, i32, i32) {
    let width = (w as f32 * (1. - 104. / 358. * (1. - t).powi(2))).round() as i32;
    let height = (h as f32 * (34. / 144. + 110. / 144. * t)).round() as i32;
    ((w - width) / 2, width, height)
}
pub fn shape_island(out: &mut [u32], p: Profile, t: f32, background: Option<&[u32]>, glass: bool) {
    let [_, _, w, h] = p.bounds;
    let (_, width, height) = island_bounds(w, h, t);
    let half = width as f32 * 0.5;
    let mid = height as f32 * 0.5;
    let radius = mid.min(if glass { p.radius as f32 } else { 20. });
    for (j, row) in out.chunks_exact_mut(w as usize).enumerate() {
        if j >= height as usize {
            row.fill(0);
            continue;
        }
        for (i, pixel) in row.iter_mut().enumerate() {
            let (d, nx, ny) = surface(
                i as f32 + 0.5 - w as f32 * 0.5,
                j as f32 + 0.5 - mid,
                half,
                mid,
                radius,
            );
            if d < -0.5 {
                *pixel = 0;
                continue;
            }
            let edge = (1. - d.max(0.) / 9.).max(0.);
            let reveal = ((t - 0.10) * 2.1).clamp(0., 1.) * (1. - edge * (1. - t));
            let base = background.map_or(p.base | 0xff000000, |b| b[j * w as usize + i]);
            *pixel = mix(base, *pixel, (reveal * 256.) as u32);
            if glass {
                let light =
                    (0.35 + 0.65 * (nx + ny).abs()) * edge.powi(4) * (1. - t) * p.shine as f32 * 3.;
                *pixel = mix(*pixel, p.light | 0xff000000, light.min(184.) as u32);
            }
            if d < 0.5 {
                *pixel = mix(0, *pixel, ((d + 0.5) * 256.) as u32);
            }
        }
    }
}

/// Fixed-point colour interpolation in BGRA. Each pair of lanes has 8 spare bits.
#[inline]
fn mix(a: u32, b: u32, t: u32) -> u32 {
    let f = |a: u32, b: u32| (((a & 0xff00ff) * (256 - t) + (b & 0xff00ff) * t) >> 8) & 0xff00ff;
    f(a, b) | (f(a >> 8, b >> 8) << 8)
}
#[inline]
fn sample(data: &[u32], w: usize, h: usize, x: f32, y: f32) -> u32 {
    let x = x.clamp(0., w as f32 - 1.);
    let y = y.clamp(0., h as f32 - 1.);
    let i = y as usize * w + x as usize;
    let j = i + usize::from((x as usize) + 1 < w);
    let next = if y as usize + 1 < h { w } else { 0 };
    let fx = ((x - x as usize as f32) * 256.) as u32;
    let fy = ((y - y as usize as f32) * 256.) as u32;
    mix(
        mix(data[i], data[j], fx),
        mix(data[i + next], data[j + next], fx),
        fy,
    )
}
/// Bilinear reconstruction of a separable blur on a reduced grid. The high
/// frequency image is retained for the bevel so fine straight edges can bend.
fn diffuse(raw: &[u32], w: usize, h: usize, step: usize) -> (Vec<u32>, usize, usize) {
    let (a, b) = (w.div_ceil(step), h.div_ceil(step));
    let mut grid = vec![0; a * b];
    for (j, chunk) in raw.chunks(step * w).enumerate() {
        for i in 0..a {
            let (mut r, mut g, mut b, mut n) = (0, 0, 0, 0);
            for row in chunk.chunks_exact(w) {
                for &p in &row[i * step..((i + 1) * step).min(w)] {
                    r += (p >> 16) & 255;
                    g += (p >> 8) & 255;
                    b += p & 255;
                    n += 1;
                }
            }
            grid[j * a + i] = (r / n) << 16 | (g / n) << 8 | (b / n);
        }
    }
    let mut out = vec![0; a * b];
    for y in 0..b {
        for x in 0..a {
            let i = y * a + x;
            out[i] = mix(
                grid[i],
                mix(
                    grid[i - usize::from(x > 0)],
                    grid[i + usize::from(x + 1 < a)],
                    128,
                ),
                128,
            )
        }
    }
    for y in 0..b {
        for x in 0..a {
            let i = y * a + x;
            grid[i] = mix(
                out[i],
                mix(
                    out[i - if y > 0 { a } else { 0 }],
                    out[i + if y + 1 < b { a } else { 0 }],
                    128,
                ),
                128,
            )
        }
    }
    (grid, a, b)
}
/// Local distance to a rounded rectangle and the outward unit normal.
fn surface(x: f32, y: f32, hw: f32, hh: f32, r: f32) -> (f32, f32, f32) {
    let (dx, dy) = (x.abs() - hw + r, y.abs() - hh + r);
    if dx > 0. && dy > 0. {
        let l = (dx * dx + dy * dy).sqrt();
        (r - l, x.signum() * dx / l, y.signum() * dy / l)
    } else if dx > dy {
        (r - dx, x.signum(), 0.)
    } else {
        (r - dy, 0., y.signum())
    }
}
// Transmission uses the brightness of the theme. A warm accent must not
// become the illuminant of every surface when no glass tint was chosen.
fn neutral(rgb: u32) -> u32 {
    let y = (((rgb >> 16) & 255) * 54 + ((rgb >> 8) & 255) * 183 + (rgb & 255) * 19 + 128) >> 8;
    y * 0x010101
}
fn optical_power(lens: i32) -> f32 {
    1. - (1. - lens as f32 / 100.).powf(2.67)
}

// Adjust incident light before applying the user's tint or compositing text.
fn vibrance(rgb: u32, luma: i32, saturation: i32) -> u32 {
    let channel = |v: i32| (luma + (((v - luma) * saturation) >> 8)).clamp(0, 255) as u32;
    channel((rgb >> 16 & 255) as i32) << 16
        | channel((rgb >> 8 & 255) as i32) << 8
        | channel((rgb & 255) as i32)
}

/// Snell's law, air into glass. The gradient approaches zero at the flat centre.
fn offset(depth: f32, bevel: f32, lens: f32) -> f32 {
    let t = (1. - depth / bevel).clamp(0., 1.);
    // Ease both ends of the normal field. The derivative of the Snell
    // displacement stays below 0.82 even at maximum strength.
    let sine = 0.90 * t * t * (3. - 2. * t);
    let cos = (1. - sine * sine).max(0.).sqrt();
    let transmitted = sine / 1.49;
    let ct = (1. - transmitted * transmitted).sqrt();
    let tan = (sine * ct - cos * transmitted) / (cos * ct + sine * transmitted);
    tan * bevel * 0.92 * lens.clamp(0., 1.)
}
// Estimate fine strokes independently of the scene colour. Two opposite
// gradients a couple of pixels apart identify thin marks, not a solid edge.
// Smooth the density field spatially to avoid visible boundaries as text scrolls.
fn detail_map(raw: &[u32], w: usize, h: usize) -> (Vec<u32>, usize, usize) {
    let (a, b) = (w.div_ceil(16), h.div_ceil(16));
    let mut scores = vec![0u32; a * b];
    let luma = |i: usize| {
        let p = raw[i];
        (((p >> 16 & 255) * 54 + (p >> 8 & 255) * 183 + (p & 255) * 19) >> 8) as i32
    };
    for y in 2..h.saturating_sub(2) {
        for x in (2 + (y / 2 % 2)..w.saturating_sub(2)).step_by(2) {
            let i = y * w + x;
            let v = luma(i);
            let peak = |k: usize| {
                let l = v - luma(i - k);
                let r = v - luma(i + k);
                if l * r > 0 {
                    l.abs().min(r.abs())
                } else {
                    0
                }
            };
            scores[y / 16 * a + x / 16] += (peak(2).max(peak(2 * w)) - 18).clamp(0, 82) as u32;
        }
    }
    for value in &mut scores {
        *value = (*value * 255 / 740).min(255);
    }
    let (map, _, _) = diffuse(&scores, a, b, 1);
    diffuse(&map, a, b, 1)
}
/// The settings preview uses only the drawn thumbnail.
pub fn preview(g: &crate::paint::Canvas, c: &Config, k: &str, [x, y, w, h]: [i32; 4]) {
    let raw: Vec<_> = g
        .data
        .chunks_exact(g.w as usize)
        .skip(y as usize)
        .take(h as usize)
        .flat_map(|row| row[x as usize..(x + w) as usize].iter().copied())
        .collect();
    let mut layer = crate::paint::Canvas::new(w, h);
    let mut p = Profile::from(c, k, [0, 0, w, h]);
    p.dock = false; // The preview already excludes the lift margins.
    layer.data.copy_from_slice(&refract(p, &raw));
    if k == "island" {
        let opacity = c.n("ia", 100).clamp(20, 100) as u32 * 256 / 100;
        for pixel in &mut layer.data {
            *pixel = mix(0, *pixel, opacity);
        }
    }
    g.blit(&layer, x, y);
}

fn refract(p: Profile, raw: &[u32]) -> Vec<u32> {
    let [_, _, width, height] = p.bounds;
    let (w, h) = (width as usize, height as usize);
    if p.dock {
        let mut face = p;
        face.dock = false;
        face.bounds[1] += 16;
        face.bounds[3] = height - 24;
        face.radius = p.radius.clamp(1, 30);
        let mut result = vec![0; w * h];
        let region = 16 * w..(h - 8) * w;
        result[region.clone()].copy_from_slice(&refract(face, &raw[region]));
        return result;
    }
    let (hw, hh) = (width as f32 * 0.5, height as f32 * 0.5);
    let radius = (p.radius as f32).min(hw.min(hh));
    // Recover highlights on
    // low-contrast surfaces using only a sparse sample of the same local backdrop.
    let mut mean = 0f32;
    let mut square = 0f32;
    let mut count = 0f32;
    for &pixel in raw.iter().step_by(113) {
        let l = ((pixel >> 16 & 255) * 54 + (pixel >> 8 & 255) * 183 + (pixel & 255) * 19) as f32
            / 256.;
        mean += l;
        square += l * l;
        count += 1.;
    }
    let spread = (square / count - (mean / count).powi(2)).max(0.).sqrt();
    let calm = (1. - spread / 64.).clamp(0., 1.);
    // Changing contrast should affect light, never move the image.
    let strength = optical_power(p.lens);
    let bevel = radius.max(1.).min(hh * 0.94).min(hw * 0.94);
    let density = p.density as f32 * 0.01;
    let mut out = vec![0; w * h];
    // Never change the blur kernel as a window moves over text.
    // A compact capsule needs a clear core and a noticeably curved shoulder.
    let strip = height <= 64;
    let compact = height <= 200;
    // A clear optical face and a separate privacy blur for small background
    // lettering. Preserve broad contours so the child lenses can bend them.
    let step = 1
        + (p.blur as usize).pow(2)
            * (if strip {
                5
            } else if compact {
                7
            } else {
                15
            })
            / 1296;
    // The thin shoulder transmits a narrower cone of rays than the frosted face.
    let shoulder_step = 1 + p.blur as usize / 25;
    let (edge_map, ew, eh) = if shoulder_step > 1 {
        diffuse(raw, w, h, shoulder_step)
    } else {
        (Vec::new(), 0, 0)
    };
    let edge_inv = 1. / shoulder_step as f32;
    let edge_ray = |x: f32, y: f32| {
        if shoulder_step == 1 {
            sample(raw, w, h, x - 0.5, y - 0.5)
        } else {
            sample(&edge_map, ew, eh, x * edge_inv - 0.5, y * edge_inv - 0.5)
        }
    };
    let saturation = p.saturation * 256 / 50;
    let wash = p.wash as f32 / 100.;
    let (details, dw, dh) = detail_map(raw, w, h);
    let has_details = p.blur > 0 && details.iter().any(|&v| v > 0);
    let diffusion = (p.blur as f32 / 14.).clamp(0., 1.);
    let broad_step = if w * h > 360000 {
        (1 + p.blur as usize).min(32)
    } else {
        (1 + p.blur as usize / 2).min(16)
    };
    let (broad, bw, bh) = if has_details {
        diffuse(raw, w, h, broad_step)
    } else {
        (Vec::new(), 0, 0)
    };
    let broad_inv = 1. / broad_step as f32;
    let (low, a, b) = diffuse(raw, w, h, step);
    let inv = 1. / step as f32;
    let tint = mix(mix(neutral(p.base), p.base, 40), p.tint, 84);
    let illuminant = mix(neutral(p.light), p.light, 52);
    let zoom_x = strength * (hw * 0.09).min(5.) / hw;
    let tint_weight = density.powf(7.);
    // The white point controls transmitted highlights separately from the
    // dark tint. Calculate once per surface so adjacent rays remain coherent.
    let white = (1. - density.powf(1.65)).max(0.001);
    let transmission = 1. - tint_weight;
    let compression = (transmission / white).max(1.).powi(2) - 1.;
    // Cache the tone curve for the whole frame. Each of the 256 entries
    // represents the transmission of one background luminance level.
    let tone: [f32; 256] = std::array::from_fn(|level| {
        let l = level as f32 / 255.;
        1. - transmission / (1. + compression * l * l).sqrt()
    });
    // Only the already diffuse, flat interior is band limited. Keep
    // curvature, clear glass, text and controls at native resolution.
    let sparse = step >= 4 && w * h >= 150000 && w >= 128 && h >= 128;
    let margin = (radius.ceil() as usize + 4).next_multiple_of(4);
    let far_x = (w.saturating_sub(margin)) & !3;
    let far_y = (h.saturating_sub(margin)) & !3;
    let gloss = p.shine as f32 * (1. + 0.16 * calm);
    let zoom_y = strength * (hh * 0.09).min(5.) / hh;
    for y in 0..h {
        let yy = y as f32 + 0.5;
        let py0 = yy - (yy - hh) * zoom_y;
        let v = py0 * inv - 0.5;
        let vertical = (1. - yy / height as f32).powi(5);
        for x in 0..w {
            let xx = x as f32 + 0.5;
            if sparse && x >= margin && x <= far_x && y >= margin && y <= far_y && (x | y) & 3 != 0
            {
                continue;
            }
            let px0 = xx - (xx - hw) * zoom_x;
            let i = y * w + x;
            let nearest = xx.min(width as f32 - xx).min(yy.min(height as f32 - yy));
            let (mut d, nx, ny) = if nearest <= bevel.max(radius) {
                surface(xx - hw, yy - hh, hw, hh, radius)
            } else {
                (nearest, 0., 0.)
            };
            if d < -0.5 {
                continue;
            }
            // The face is flat before the corner normals meet.
            let coverage = ((d + 0.5) * 256.).clamp(0., 256.) as u32;
            d = d.max(0.);
            let mut glint = 0.;
            let mut transparency = 1.;
            let mut rgb;
            let (mut bx, mut by) = (px0, py0);
            if d < bevel {
                let t = 1. - d / bevel;
                let curve = t * t * (3. - 2. * t);
                let shift = offset(d, bevel, strength);
                bx -= nx * shift;
                by -= ny * shift;
                let soft = sample(&low, a, b, bx * inv - 0.5, by * inv - 0.5);
                let mut sharp = edge_ray(bx, by);
                // Split only the outermost grazing rays, below one pixel at
                // normal strength. Text is composited after optical sampling.
                if t > 0.72 {
                    let separation = (t - 0.72) * strength * 3.1;
                    sharp = (edge_ray(bx + nx * separation, by + ny * separation) & 0xff0000)
                        | (sharp & 0xff00)
                        | (edge_ray(bx - nx * separation, by - ny * separation) & 255);
                }
                // Trace both entry and exit interfaces. The second image folds
                // only at the rim, preserving the orientation of the main view.
                let path = curve * strength;
                if path > 0.01 {
                    let through = shift * (1. + 0.5 * curve) + path * bevel * 0.52;
                    let rear = edge_ray(bx - nx * through, by - ny * through);
                    sharp = mix(sharp, rear, (path * (2. - path) * 252.) as u32);
                }
                let clarity = curve * (2. - strength) * strength * 246.;
                rgb = mix(soft, sharp, clarity as u32);
                // The normal tips towards the viewer as the bevel flattens.
                // Two opposing light sources reflect at different angles.
                let nz = (1. - curve * curve).max(0.).sqrt();
                let fresnel = (1. - nz).powi(5);
                let along = (xx - hw) / hw * ny.abs() + (yy - hh) / hh * nx.abs();
                let top = (-(nx * 0.55 + ny * 0.83) - along * 0.29).clamp(0., 1.);
                let bottom = ((nx * 0.84 + ny * 0.54) + along * 0.31).clamp(0., 1.);
                let rim = (1. - d / 1.85).max(0.).powi(2);
                let key = (0.50 * curve * top + 0.866 * nz).min(1.).powi(64);
                let bounce = (0.77 * curve * bottom + 0.638 * nz).min(1.).powi(48);
                glint = (0.17 + top * top + bottom * bottom) * (1.55 * fresnel + 6.9 * rim)
                    + curve * (1.7 * key + 0.99 * bounce)
                    + curve.powi(3) * (0.18 + 0.52 * (top + bottom));
                transparency = 1. - 0.81 * curve * curve;
            } else {
                rgb = sample(&low, a, b, px0 * inv - 0.5, v);
            }
            let fine = if has_details {
                sample(&details, dw, dh, bx / 16. - 0.5, by / 16. - 0.5) as f32 / 255.
            } else {
                0.
            };
            let fine = (fine * 2.35).min(1.);
            let cover = fine * fine * (3. - 2. * fine) * diffusion;
            if cover > 0. {
                let veil = sample(&broad, bw, bh, bx * broad_inv - 0.5, by * broad_inv - 0.5);
                rgb = mix(
                    rgb,
                    veil,
                    (cover * (254. - 18. * (1. - transparency))) as u32,
                );
            }
            // Preserve a dark text bed over bright windows without turning
            // low-light scenes into a uniform dark pane.
            let sum = ((rgb >> 16) & 255) * 54 + ((rgb >> 8) & 255) * 183 + (rgb & 255) * 19;
            let luma = sum as f32 * (1. / 65280.);
            rgb = vibrance(rgb, ((sum + 128) >> 8) as i32, saturation);
            let bright = ((luma - 0.25) * 1.35).clamp(0., 1.);
            // Compress bright backgrounds monotonically, retaining local contrast.
            // Preserve saturated contours that would clip to the same white point
            // as a neutral page. Keep fully opaque tint and greys unchanged.
            let (red, green, blue) = ((rgb >> 16) & 255, (rgb >> 8) & 255, rgb & 255);
            let chroma = (red.max(green).max(blue) - red.min(green).min(blue)) as f32 / 255.;
            let attenuation = tone[((sum + 128) >> 8) as usize] * (1. - chroma * white * 0.94);
            let weight = attenuation * (transparency + (1. - transparency) * cover * 0.68);
            rgb = mix(rgb, tint, (weight * 256.) as u32);
            // A diffuse surface wash, optically separate from specular shine.
            let surface_light = wash * (1. - bright * 0.76) * (6. + 22. * vertical + 4. * calm);
            rgb = mix(rgb, illuminant, surface_light as u32);
            let sheen = glint + vertical * 0.19;
            let result = mix(rgb, illuminant, (sheen * gloss).min(228.) as u32);
            out[i] = mix(0, result | 0xff000000, coverage);
        }
    }
    if sparse {
        // Reconstruct from the grid with separable linear filtering.
        for y in (margin..=far_y).step_by(4) {
            for x in (margin..far_x).step_by(4) {
                let i = y * w + x;
                let (a, b) = (out[i], out[i + 4]);
                out[i + 1] = mix(a, b, 64);
                out[i + 2] = mix(a, b, 128);
                out[i + 3] = mix(a, b, 192);
            }
            if y > margin {
                for x in margin..=far_x {
                    let i = y * w + x;
                    let (a, b) = (out[i - 4 * w], out[i]);
                    out[i - 3 * w] = mix(a, b, 64);
                    out[i - 2 * w] = mix(a, b, 128);
                    out[i - w] = mix(a, b, 192);
                }
            }
        }
    }
    out
}
/// Secondary surfaces bend the already transmitted scene. Text and glyphs are
/// painted afterwards and are never sampled or magnified.
fn control_lens(
    p: Profile,
    glass: [i32; 5],
    hot: (i32, i32),
    pulse: Pulse,
    scene: &[u32],
    ink: &[u32],
    out: &mut [u32],
) {
    let [_, _, w, h] = p.bounds;
    let [x, y, width, height, r] = glass;
    let (hw, hh) = (width as f32 * 0.5, height as f32 * 0.5);
    let press = pulse.lift(x, y, width, height);
    let inflation = (1.95 * press + 0.25 * press * press).min(2.5);
    let radius = (r as f32).min(hw.min(hh)) + inflation;
    let strength = optical_power(p.lens);
    let bevel = radius.max(1.).min(hh * 0.86).min(hw * 0.86);
    let (mx, my) = hot;
    // Ease in the optical tilt before the pointer crosses the edge.
    let vx = (mx - x) as f32 - hw;
    let vy = (my - y) as f32 - hh;
    let proximity = if mx < 0 || my < 0 {
        0.
    } else {
        (1. - ((vx.abs() - hw).max(0.).powi(2) + (vy.abs() - hh).max(0.).powi(2)) / 6400.)
            .clamp(0., 1.)
            .powi(2)
    };
    let tilt = (
        (vx / hw).clamp(-1., 1.) * proximity,
        (vy / hh).clamp(-1., 1.) * proximity,
    );
    let power = 1. + proximity * 0.28 + press * 0.52;
    let shine = p.shine as f32;
    for j in (y - 3).max(0)..(y + height + 6).min(h) {
        let dy = (j - y) as f32 + 0.5 - hh;
        for i in (x - 4).max(0)..(x + width + 4).min(w) {
            let dx = (i - x) as f32 + 0.5 - hw;
            let (d, nx, ny) = surface(dx, dy, hw + inflation, hh + inflation, radius);
            let idx = (j * w + i) as usize;
            if scene[idx] >> 24 != 255 {
                continue;
            }
            if d < -0.5 {
                let shadow = (1. + (d + ny * 1.55) / 4.2).clamp(0., 1.);
                if shadow > 0. {
                    out[idx] = mix(
                        out[idx],
                        0xff000000,
                        (shadow * shadow * 34. * (1. - (ink[idx] >> 24) as f32 / 255.)) as u32,
                    )
                }
                continue;
            }
            let edge = (1. - d / bevel).clamp(0., 1.);
            let shift = offset(d.max(0.), bevel, strength * power) * (1.65 + 0.72 * edge);
            let magnify = 0.045 + press * 0.075;
            let px = i as f32 - nx * shift - (dx * magnify + tilt.0 * 4.) * strength;
            let py = j as f32 - ny * shift - (dy * magnify + tilt.1 * 4.) * strength;
            let mut under = sample(scene, w as usize, h as usize, px, py);
            if under >> 24 < 255 {
                under = scene[idx];
            }
            // At grazing incidence a second, reversed view of the environment
            // rides the inside shoulder, separate from the transmitted image.
            if edge > 0.41 {
                let ray = (edge - 0.41) * 1.695;
                let reach = (0.24 + 0.69 * ray) * hw.min(hh).min(42.) * strength;
                let sx = i as f32 + nx * reach - tilt.0 * 6.;
                let sy = j as f32 + ny * reach - tilt.1 * 6.;
                let inset = sx.min(sy).min(w as f32 - 1. - sx).min(h as f32 - 1. - sy);
                if inset > 0. {
                    let env = sample(scene, w as usize, h as usize, sx, sy);
                    if env >> 24 == 255 {
                        let visible = (inset / 7.).min(1.);
                        under = mix(under, env, (ray * ray * strength * visible * 154.) as u32);
                    }
                }
            }
            let angular =
                ((nx * 0.66 + ny * 0.75) + ny.abs() * dx / hw * 0.48 + nx.abs() * dy / hh * 0.52)
                    .abs()
                    .min(1.);
            let rim = (1. - d.max(0.) / 2.4).max(0.).powi(2);
            let hot_spot = proximity
                * (1. - ((vx - dx).powi(2) + (vy - dy).powi(2)) / 6200.)
                    .max(0.)
                    .powi(2);
            let reflection = (0.12 + 0.88 * angular.powi(4) + hot_spot * 0.72)
                * (rim * 6.7 + edge.powi(8) * 1.1);
            let band = (1. - (edge - 0.64).abs() / 0.32).max(0.).powi(2);
            let light = (0.5 - 0.5 * dy / hh).powi(3) * 0.34
                + band * (0.16 + 0.73 * (1. - angular))
                + edge.powi(3) * 0.25;
            let reflected = mix(
                under,
                p.light | 0xff000000,
                ((reflection + light) * shine * power).min(200.) as u32,
            );
            let f = ink[idx];
            let a = f >> 24;
            let col =
                0xff000000 | ((f & 0xffffff) + (mix(0, reflected, 256 - a - (a >> 7)) & 0xffffff));
            out[idx] = mix(out[idx], col, ((d + 0.5) * 256.).clamp(0., 256.) as u32);
        }
    }
}
pub fn composite(fg: &[u32], bg: &[u32], out: &mut [u32]) {
    for ((&f, &b), dst) in fg.iter().zip(bg).zip(out) {
        if f == 0 {
            *dst = b;
            continue;
        }
        let cov = b >> 24;
        if cov == 0 {
            *dst = 0;
            continue;
        }
        let a = f >> 24;
        let scaled = if cov < 255 { mix(0, f, cov + 1) } else { f };
        let behind = mix(0, b, 256 - a - (a >> 7));
        *dst = 0xff000000 & b | ((scaled & 0xffffff) + (behind & 0xffffff))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Header {
    width: u32,
    height: u32,
    format: [u32; 4],
    stride: u32,
    offset: u32,
    size: usize,
}
type Callback =
    unsafe extern "system" fn(HWND, *mut u8, Header, *mut u8, Header, RECT, RECT, HRGN) -> i32;
#[link(name = "Magnification")]
extern "system" {
    fn MagInitialize() -> i32;
    fn MagUninitialize() -> i32;
    fn MagSetWindowSource(h: HWND, rect: RECT) -> i32;
    fn MagSetImageScalingCallback(h: HWND, cb: Option<Callback>) -> i32;
    fn MagSetWindowFilterList(h: HWND, mode: u32, count: i32, list: *mut HWND) -> i32;
}
struct Magnifier(bool);
impl Drop for Magnifier {
    fn drop(&mut self) {
        if self.0 {
            unsafe {
                MagUninitialize();
            }
        }
    }
}
thread_local! {
    static SAMPLE:std::cell::Cell<(*mut u32,usize,usize)>=const {std::cell::Cell::new((std::ptr::null_mut(),0,0))};
    static RECEIVED:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
}
unsafe extern "system" fn receive(
    _: HWND,
    src: *mut u8,
    info: Header,
    _: *mut u8,
    _: Header,
    _: RECT,
    _: RECT,
    _: HRGN,
) -> i32 {
    let (ptr, w, h) = SAMPLE.get();
    let stride = info.stride as usize;
    if ptr.is_null()
        || src.is_null()
        || w != info.width as usize
        || h != info.height as usize
        || stride < w * 4
        || info.size < stride * h
    {
        return 0;
    }
    for y in 0..h {
        // The native x64 magnifier supplies little-endian BGRA.
        std::ptr::copy_nonoverlapping(src.add(y * stride), ptr.add(y * w).cast::<u8>(), w * 4);
    }
    RECEIVED.set(true);
    1
}
struct Buffer {
    filter: Vec<HWND>,
    host: HWND,
    mag: HWND,
    w: i32,
    h: i32,
    pixels: Vec<u32>,
}
impl Buffer {
    unsafe fn new(w: i32, h: i32) -> Option<Self> {
        let mut b = Self {
            host: null_mut(),
            filter: Vec::new(),
            mag: null_mut(),
            w,
            h,
            pixels: vec![0; (w * h) as usize],
        };
        b.host = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            windows_sys::w!("Static"),
            null(),
            WS_POPUP,
            0,
            0,
            w,
            h,
            null_mut(),
            null_mut(),
            null_mut(),
            null(),
        );
        if b.host.is_null() {
            return None;
        }
        b.mag = CreateWindowExW(
            0,
            windows_sys::w!("Magnifier"),
            null(),
            WS_CHILD | WS_VISIBLE,
            0,
            0,
            w,
            h,
            b.host,
            null_mut(),
            null_mut(),
            null(),
        );
        if b.mag.is_null() || MagSetImageScalingCallback(b.mag, Some(receive)) == 0 {
            return None;
        }
        Some(b)
    }
    unsafe fn read(&mut self, hwnd: HWND, p: Profile, surfaces: &mut [HWND]) -> Option<&[u32]> {
        let [x, y, w, h] = p.bounds;
        let mut rect = zeroed();

        if IsWindowVisible(hwnd) == 0
            || GetWindowRect(hwnd, &mut rect) == 0
            || [
                rect.left,
                rect.top,
                rect.right - rect.left,
                rect.bottom - rect.top,
            ] != p.bounds
        {
            return None;
        }
        if x < 0 || y < 0 || x + w > GetSystemMetrics(0) || y + h > GetSystemMetrics(1) {
            return None;
        }
        // Install the filter after the HWND is visible at its final size.
        // This only affects our local lens. Screen sharing still sees every window.
        if !surfaces.contains(&hwnd) {
            return None;
        }
        if self.filter != surfaces {
            if MagSetWindowFilterList(self.mag, 0, surfaces.len() as i32, surfaces.as_mut_ptr())
                == 0
            {
                return None;
            }
            self.filter.clear();
            self.filter.extend_from_slice(surfaces);
        }
        RECEIVED.set(false);
        SAMPLE.set((self.pixels.as_mut_ptr(), w as usize, h as usize));
        let ok = MagSetWindowSource(self.mag, rect);
        SAMPLE.set((null_mut(), 0, 0));
        (ok != 0 && RECEIVED.get()).then_some(self.pixels.as_slice())
    }
}
impl Drop for Buffer {
    fn drop(&mut self) {
        unsafe {
            if !self.mag.is_null() {
                MagSetImageScalingCallback(self.mag, None);
            }
            if !self.host.is_null() {
                DestroyWindow(self.host);
            }
        }
    }
}
// Magnification binds capture callbacks to the initializing thread. Keep
// all filters on that thread and perform the more expensive optics separately.
enum Request {
    Read(isize, Profile, Sender<Option<Vec<u32>>>),
    Forget(isize),
}
struct Reader {
    tx: Option<Sender<Request>>,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl Reader {
    fn new() -> Option<Self> {
        let (tx, rx) = mpsc::channel();
        let thread = std::thread::Builder::new()
            .name("Yozakura backdrop".into())
            .spawn(move || {
                let service = Magnifier(unsafe { MagInitialize() != 0 });
                if !service.0 {
                    return;
                }
                let mut buffers = std::collections::HashMap::<isize, Buffer>::new();
                let mut surfaces = Vec::with_capacity(5);
                while let Ok(request) = rx.recv() {
                    match request {
                        Request::Forget(h) => {
                            buffers.remove(&h);
                        }
                        Request::Read(h, p, reply) => {
                            let [_, _, w, height] = p.bounds;
                            if !buffers.get(&h).is_some_and(|b| b.w == w && b.h == height) {
                                buffers.remove(&h);
                                if let Some(b) = unsafe { Buffer::new(w, height) } {
                                    buffers.insert(h, b);
                                }
                            }
                            surfaces.clear();
                            surfaces.extend(
                                buffers
                                    .keys()
                                    .map(|&id| id as HWND)
                                    .filter(|&id| unsafe { IsWindowVisible(id) != 0 }),
                            );
                            let raw = buffers
                                .get_mut(&h)
                                .and_then(|b| unsafe { b.read(h as HWND, p, &mut surfaces) })
                                .map(<[u32]>::to_vec);
                            let _ = reply.send(raw);
                        }
                    }
                }
            })
            .ok()?;
        Some(Self {
            tx: Some(tx),
            thread: Some(thread),
        })
    }
}
impl Drop for Reader {
    fn drop(&mut self) {
        self.tx.take();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
thread_local! {static READER:Option<Reader>=Reader::new();}
type Frame = Option<(Profile, Vec<u32>)>;
pub struct Lens {
    profile: Profile,
    sender: Option<Sender<Profile>>,
    ready: Arc<Mutex<Frame>>,
    pub pixels: Vec<u32>,
    worker: Option<std::thread::JoinHandle<()>>,
}
// A moving meniscus displaces only the upper surface. Paint the original
// icon pixels last so they may extend above the lens without clipping.
fn paint_dock(p: Profile, scene: &[u32], canvas: &crate::paint::Canvas, out: &mut [u32]) {
    let w = canvas.w as usize;
    let motion = canvas.dock.get();
    let radius = p.radius.clamp(1, 30) as f32;
    let shine = p.shine as f32;
    out.copy_from_slice(scene);
    for x in 0..w {
        let side = (x.min(w - 1 - x) as f32 + 0.5 - radius).clamp(0., 24.) / 24.;
        if side <= 0. {
            continue;
        }
        let dx = x as f32 - motion.x;
        let falloff = |width: f32| (1. - (dx / width).powi(2)).max(0.).powi(3);
        let peak = falloff(72.) * motion.amount;
        let wave = (9. * peak - 2.8 * falloff(120.) * motion.amount) * side;
        let glint = side * (0.24 + falloff(158.) * motion.amount * 0.76);
        for y in 8..41 {
            let d = y as f32 + 0.5 - 16. + wave;
            if d <= -0.5 {
                continue;
            }
            let i = y * w + x;
            let t = (1. - d.max(0.) / 24.).max(0.);
            let mut bg = if wave.abs() > 0.01 {
                sample(
                    scene,
                    w,
                    canvas.h as usize,
                    x as f32 + dx * peak * t * t * 0.18,
                    (y as f32 + wave * t * t).max(16.),
                )
            } else {
                scene[i]
            };
            let flare = (1. - d.max(0.) / 2.5).max(0.).powi(2);
            let weight = (glint * (flare * 10.4 + t.powi(9) * 1.5) * shine).min(236.);
            bg = mix(bg, 0xff000000 | p.light, weight as u32);
            out[i] = mix(0, bg, ((d + 0.5) * 256.).clamp(0., 256.) as u32);
        }
    }
    for (dst, &fg) in out.iter_mut().zip(&canvas.data) {
        let a = fg >> 24;
        if a > 0 {
            *dst = fg.saturating_add(mix(0, *dst, 256 - a - (a >> 7)))
        }
    }
}
pub fn verify_dock(s: &crate::ui::State, w: i32, h: i32) {
    let p = Profile::from(&s.cfg, "bar", [0, 0, w, h]);
    assert!(p.dock);
    let g = crate::paint::Canvas::new(w, h);
    crate::ui::draw_layer(&g, s, "bar", (-1, -1), true);
    let mut frame = vec![0; g.data.len()];
    let bg = refract(p, &vec![0x132344; g.data.len()]);
    paint_dock(p, &bg, &g, &mut frame);
    assert_eq!(frame[(45 * w + w / 2) as usize] >> 24, 255);
    assert!(frame[..w as usize].iter().all(|v| *v == 0));
    assert!(frame[((h - 8) * w) as usize..].iter().all(|v| *v == 0));
}
impl Lens {
    pub fn start(hwnd: HWND, p: Profile) -> Option<Self> {
        let reader = READER.with(|r| r.as_ref()?.tx.clone())?;
        let (sender, rx) = mpsc::channel::<Profile>();
        let ready = Arc::new(Mutex::new(None));
        let result = ready.clone();
        let handle = hwnd as isize;
        let worker = std::thread::Builder::new()
            .name("Yozakura optical surface".into())
            .spawn(move || {
                let mut profile = p;
                let mut previous = Vec::new();
                let mut still = 0u32;
                loop {
                    let started = std::time::Instant::now();
                    let [_, _, w, h] = profile.bounds;
                    let window = handle as HWND;
                    let (reply, received) = mpsc::channel();
                    if reader.send(Request::Read(handle, profile, reply)).is_err() {
                        break;
                    }
                    if let Ok(Some(raw)) = received.recv_timeout(Duration::from_millis(200)) {
                        if raw == previous {
                            still = still.saturating_add(1)
                        } else {
                            still = 0;
                            let pixels = refract(profile, &raw);
                            previous = raw;
                            *result.lock().unwrap() = Some((profile, pixels));
                            unsafe {
                                PostMessageW(window, FRAME, 0, 0);
                            }
                        }
                    }
                    let delay = if w * h >= 150000 {
                        if still >= 16 {
                            55
                        } else if still >= 4 {
                            32
                        } else {
                            16
                        }
                    } else if still >= 16 {
                        180
                    } else if still >= 4 {
                        80
                    } else if h <= 60 {
                        31
                    } else {
                        17
                    };
                    match rx.recv_timeout(
                        Duration::from_millis(delay)
                            .saturating_sub(started.elapsed())
                            .max(Duration::from_millis(2)),
                    ) {
                        Ok(next) => {
                            profile = rx.try_iter().last().unwrap_or(next);
                            previous.clear();
                            still = 0;
                        }
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                        Err(mpsc::RecvTimeoutError::Timeout) => {}
                    }
                }
                let _ = reader.send(Request::Forget(handle));
            });
        if worker.is_err() {
            return None;
        }
        Some(Self {
            profile: p,
            sender: Some(sender),
            ready,
            worker: worker.ok(),
            pixels: vec![],
        })
    }
    pub fn paint(
        &self,
        canvas: &crate::paint::Canvas,
        out: &mut [u32],
        hot: (i32, i32),
        pulse: Pulse,
    ) {
        Self::paint_frame(self.profile, &self.pixels, canvas, out, hot, pulse)
    }
    fn paint_frame(
        p: Profile,
        pixels: &[u32],
        canvas: &crate::paint::Canvas,
        out: &mut [u32],
        hot: (i32, i32),
        pulse: Pulse,
    ) {
        let ink = &canvas.data;
        if p.dock {
            paint_dock(p, pixels, canvas, out);
            return;
        }
        composite(ink, pixels, out);
        for &rect in canvas.lenses.borrow().iter() {
            control_lens(p, rect, hot, pulse, pixels, ink, out)
        }
        pulse.light(p, ink, out);
        for &k in canvas.knobs.borrow().iter() {
            material::knob(p, k, pulse, out);
        }
        let [_, _, w, h] = p.bounds;
        let (mx, my) = hot;
        if mx < 0 || my < 0 || p.shine == 0 {
            return;
        }
        let (hw, hh) = (w as f32 * 0.5, h as f32 * 0.5);
        let radius = (p.radius as f32).min(hw.min(hh));
        let span = (w / 3).clamp(80, 162);
        let floor = radius.ceil() as i32 + 12;
        let (x0, x1) = ((mx - span).max(0), (mx + span).min(w));
        let apply = |x: i32, y: i32, out: &mut [u32]| {
            let (d, nx, ny) = surface(x as f32 + 0.5 - hw, y as f32 + 0.5 - hh, hw, hh, radius);
            if !(0.5..12.).contains(&d) {
                return;
            }
            let at = (y * w + x) as usize;
            if ink[at] >> 24 == 255 || out[at] >> 24 != 255 {
                return;
            }
            let dx = (mx - x) as f32;
            let dy = (my - y) as f32;
            let distance = (dx * dx + dy * dy) / (span * span) as f32;
            let weight = (1. - distance).max(0.).powi(3);
            let edge = (1. - d / 12.).powi(2);
            let tilt = (1. - (dx * nx + dy * ny) / span as f32).clamp(0., 2.);
            let lift = weight * edge * tilt;
            let shift = lift * 5. * (p.lens as f32 / 100.).sqrt();
            let ray = sample(
                pixels,
                w as usize,
                h as usize,
                x as f32 - nx * shift,
                y as f32 - ny * shift,
            );
            let visible = 1. - (ink[at] >> 24) as f32 / 255.;
            if ray >> 24 == 255 {
                out[at] = mix(out[at], ray, (lift * visible * 108.).min(196.) as u32);
            }
            let strength = lift * p.shine as f32 * (0.6 + 3.1 * (1. - d / 3.).max(0.)) * visible;
            out[at] = mix(out[at], p.light | 0xff000000, strength.min(180.) as u32);
        };
        for y in (my - span).max(0)..(my + span).min(h) {
            if y < floor || y >= h - floor {
                for x in x0..x1 {
                    apply(x, y, out)
                }
            } else {
                for x in x0..x1.min(12) {
                    apply(x, y, out)
                }
                for x in x0.max(w - 12)..x1 {
                    apply(x, y, out)
                }
            }
        }
    }
    pub fn refresh(&mut self, p: Profile, island: bool) -> bool {
        if self.profile != p {
            if self.profile.bounds != p.bounds {
                if p.dock && self.profile.dock && !self.pixels.is_empty() {
                    // A change in the running-app list must not flash the fallback.
                    let old_w = self.profile.bounds[2] as usize;
                    let new_w = p.bounds[2] as usize;
                    let old_face = self.profile.bounds[3] as usize - 24;
                    let new_face = p.bounds[3] as usize - 24;
                    let mut resized = vec![0; new_w * (new_face + 24)];
                    let edge = (old_w.min(new_w) / 3).min(32);
                    for y in 16..16 + new_face {
                        let old_y = 16 + (y - 16) * old_face / new_face;
                        for x in 0..new_w {
                            let old_x = if x < edge {
                                x
                            } else if x >= new_w - edge {
                                old_w - (new_w - x)
                            } else {
                                edge + (x - edge) * (old_w - 2 * edge) / (new_w - 2 * edge)
                            };
                            resized[y * new_w + x] = self.pixels[old_y * old_w + old_x];
                        }
                    }
                    self.pixels = resized;
                } else if island && !self.pixels.is_empty() {
                    // Keep the last filtered backdrop behind the moving capsule
                    // until the capture worker supplies the new size. No ink.
                    let [_, _, ow, oh] = self.profile.bounds;
                    let [_, _, w, h] = p.bounds;
                    let radius = (p.radius as f32).min(w.min(h) as f32 * 0.5);
                    let mut bridge = vec![0; (w * h) as usize];
                    for j in 0..h {
                        for i in 0..w {
                            let x = i as f32 + 0.5;
                            let y = j as f32 + 0.5;
                            let d = surface(
                                x - w as f32 * 0.5,
                                y - h as f32 * 0.5,
                                w as f32 * 0.5,
                                h as f32 * 0.5,
                                radius,
                            )
                            .0;
                            if d <= -0.5 {
                                continue;
                            }
                            let sx = x * ow as f32 / w as f32 - 0.5;
                            let sy = y * oh as f32 / h as f32 - 0.5;
                            let mut rgb = sample(&self.pixels, ow as usize, oh as usize, sx, sy);
                            if rgb >> 24 < 255 {
                                rgb = sample(
                                    &self.pixels,
                                    ow as usize,
                                    oh as usize,
                                    sx,
                                    oh as f32 * 0.5,
                                )
                            }
                            bridge[(j * w + i) as usize] =
                                mix(0, rgb, ((d + 0.5) * 256.).min(256.) as u32);
                        }
                    }
                    self.pixels = bridge;
                } else {
                    self.pixels.clear()
                }
            }
            self.profile = p;
            let _ = self.sender.as_ref().unwrap().send(p);
        }
        if let Some((key, pixels)) = self.ready.lock().unwrap().take() {
            // While dragging a slider, show the newest completed sample of
            // this surface. Waiting for an exact match starves live updates.
            if key == p || (key.bounds == p.bounds && key.dock == p.dock && !self.pixels.is_empty())
            {
                self.pixels = pixels;
                return true;
            }
        }
        false
    }
}
impl Drop for Lens {
    fn drop(&mut self) {
        self.sender.take();
        if let Some(t) = self.worker.take() {
            let _ = t.join();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dock_has_a_clear_margin_and_a_moving_rim() {
        use crate::{
            paint::Canvas,
            ui::{dims, draw_layer, DockMotion, State},
        };
        crate::paint::start();
        let mut s = State::new(true, (1024, 768));
        for key in ["glass", "bar", "clock", "quick", "search", "windows"] {
            s.cfg.set(key, true);
        }
        s.cfg.set("pinned", false);
        for i in 0..40 {
            s.tasks.push(crate::shell::App {
                name: "Player".into(),
                path: String::new(),
                hwnd: i + 1,
                pid: 0,
            });
        }
        let (w, h) = dims("bar", &s);
        assert!(w <= 1004);
        let c = Canvas::new(w, h);
        let hits = draw_layer(&c, &s, "bar", (-1, -1), true);
        for id in [
            "win:0",
            "overflow",
            "go:notes",
            "go:quick",
            "go:start",
            "go:search",
            "right",
            "left",
        ] {
            let hit = hits.iter().find(|h| h.action == id).unwrap();
            assert!(hit.x >= 0 && hit.x + hit.w <= w);
        }
        assert!(!hits.iter().any(|hit| hit.action == "native"));
        let p = Profile::from(&s.cfg, "bar", [0, 0, w, h]);
        let bg = refract(p, &vec![0x142641; c.data.len()]);
        let mut frame = vec![0; c.data.len()];
        let at = 12 * w as usize + 200;
        assert_eq!(bg[at], 0);
        let mut motion = DockMotion::default();
        for _ in 0..30 {
            motion.tick((200, 40), 0.016, 100, true);
        }
        c.dock.set(motion);
        paint_dock(p, &bg, &c, &mut frame);
        assert_eq!(frame[at] >> 24, 255);
        assert!(frame[..w as usize].iter().all(|v| *v == 0));
        for _ in 0..30 {
            motion.tick((-1, -1), 0.016, 100, true);
        }
        assert_eq!(motion.amount, 0.);
        assert_eq!(p.density, 0);
        for height in [48, 49, 60, 79, 80] {
            s.cfg.set("dockHeight", height);
            let (w, h) = dims("bar", &s);
            assert_eq!(h, height + 24);
            assert_eq!(ui::bar_height(&s.cfg), height + 10);
            verify_dock(&s, w, h);
        }
        s.cfg.set("glass", false);
        assert_eq!(dims("bar", &s), (1024, 48));
    }
    #[test]
    fn shoulder_never_inverts_the_background() {
        for bevel in [6., 12., 16., 26., 42.] {
            for power in [0.1, 0.58, 0.85, 1.] {
                let mut last = -1.;
                for i in 0..=1024 {
                    let d = bevel * i as f32 / 1024.;
                    let mapped = d * 0.88 + offset(d, bevel, power);
                    assert!(mapped > last);
                    last = mapped;
                }
            }
        }
    }

    #[test]
    fn small_strokes_are_suppressed_without_erasing_large_edges() {
        let p = Profile {
            bounds: [0, 0, 320, 192],
            dock: false,
            radius: 26,
            blur: 19,
            lens: 34,
            shine: 28,
            density: 75,
            saturation: 62,
            wash: 50,
            base: 0x17131a,
            tint: 0xd9d9d9,
            light: 0xffffff,
        };
        let scene: Vec<_> = (0..320 * 192)
            .map(|i| {
                let x = i % 320;
                if x > 200 || (x % 8 < 2 && (i / 320) % 24 < 13) {
                    0xf8f8f8
                } else {
                    0x151515
                }
            })
            .collect();
        let image = refract(p, &scene);
        let mut min = 255;
        let mut max = 0;
        for y in 40..150 {
            let v = image[320 * y + 90] & 255;
            min = min.min(v);
            max = max.max(v);
        }
        assert!(max - min < 15, "letter contrast {}", max - min);
        assert!((image[320 * 90 + 260] & 255) > max + 16);
    }

    #[test]
    fn refraction_geometry() {
        assert_eq!(offset(21., 15., 1.), 0.);
        assert_eq!(offset(1., 15., 0.), 0.);
        assert!(offset(1., 15., 0.35) > offset(6., 15., 0.35));
        let (_, nx, ny) = surface(-45., -45., 50., 50., 16.);
        assert!(nx < 0. && ny < 0. && (nx - ny).abs() < 0.001);
    }
    #[test]
    fn island_roundtrip() {
        let mut m = IslandMotion::default();
        assert_eq!(island_bounds(358, 144, m.value), (52, 254, 34));
        for open in [true, false] {
            let mut steps = 0;
            for _ in 0..32 {
                let before = m.value;
                m.step(open, 0.016, 100);
                if before != m.value {
                    steps += 1;
                }
                assert!((m.value - before).abs() < 0.19);
                assert!(if open {
                    m.value >= before
                } else {
                    m.value <= before
                });
            }
            assert!(steps > 10);
            assert_eq!(m.value, if open { 1. } else { 0. });
        }
        m.step(true, 0.016, 0);
        assert_eq!(island_bounds(358, 144, m.value), (0, 358, 144));
    }
    #[test]
    fn island_frames() {
        let p = Profile {
            bounds: [0, 0, 358, 144],
            dock: false,
            radius: 32,
            blur: 19,
            lens: 34,
            shine: 28,
            density: 75,
            saturation: 62,
            wash: 50,
            base: 0x090909,
            light: 0xffffff,
            tint: 0xd9d9d9,
        };
        let bg = vec![0xff171717; 358 * 144];
        let mut m = IslandMotion::default();
        let mut areas = std::collections::BTreeSet::new();
        for open in [true, false] {
            let mut last = if open { 0 } else { usize::MAX };
            for _ in 0..24 {
                m.step(open, 1. / 60., 100);
                let mut pixels = vec![0xffededed; 358 * 144];
                shape_island(&mut pixels, p, m.value, Some(&bg), true);
                assert_eq!(pixels[0], 0);
                assert_eq!(pixels[179 + 358 * 16] >> 24, 255);
                let area = pixels.iter().filter(|v| **v >> 24 > 127).count();
                assert!(if open { area >= last } else { area <= last });
                last = area;
                areas.insert(area);
            }
        }
        assert!(areas.len() > 15);
    }
    #[test]
    fn coloured_contour_survives_the_glass_face() {
        let p = Profile {
            bounds: [0, 0, 320, 240],
            dock: false,
            radius: 26,
            blur: 19,
            lens: 34,
            shine: 28,
            density: 76,
            saturation: 62,
            wash: 50,
            base: 0x21151d,
            tint: 0x181818,
            light: 0xfff3f4,
        };
        let raw = (0..320 * 240)
            .map(|i| {
                if (146..174).contains(&(i % 320)) {
                    0x61d0ff
                } else {
                    0x17305a
                }
            })
            .collect::<Vec<_>>();
        let image = refract(p, &raw);
        let blue = |x: usize| image[120 * 320 + x] & 255;
        assert!(blue(160) > blue(90) + 50);
        assert!(blue(160) > blue(190) + 50);
    }
    #[test]
    fn neutral_backdrops_keep_their_colour_and_light_order() {
        let base = 0x21151d;
        let p = Profile {
            bounds: [0, 0, 96, 64],
            dock: false,
            radius: 16,
            blur: 19,
            lens: 34,
            shine: 28,
            density: 76,
            saturation: 62,
            wash: 50,
            base,
            light: 0xfff3f4,
            tint: neutral(base),
        };
        let mut last = 0;
        for value in (0..256).step_by(17) {
            let pixel = refract(p, &vec![value * 0x010101; 96 * 64])[32 * 96 + 48];
            let brightness = pixel & 255;
            assert!(brightness >= last, "{last} -> {brightness} at {value}");
            last = brightness;
            assert!((pixel >> 16 & 255).abs_diff(pixel >> 8 & 255) <= 3);
        }
    }
    #[test]
    fn optical_controls_are_independent() {
        assert_eq!(vibrance(0x802040, 55, 0), 0x373737);
        assert_eq!(vibrance(0x802040, 55, 256), 0x802040);
        assert_eq!(vibrance(0xff0080, 128, 512), 0xff0080);
        let mut p = Profile {
            bounds: [0, 0, 96, 64],
            dock: false,
            radius: 16,
            blur: 19,
            lens: 34,
            shine: 28,
            density: 75,
            saturation: 0,
            wash: 0,
            base: 0x101010,
            light: 0xffffff,
            tint: 0x101010,
        };
        let scene = vec![0x504030; 96 * 64];
        let center = |p| refract(p, &scene)[32 * 96 + 48];
        let gray = center(p);
        assert_eq!(gray & 255, gray >> 16 & 255);
        p.saturation = 62;
        let colour = center(p);
        assert!(colour >> 16 & 255 > colour & 255);
        p.wash = 100;
        assert!(center(p) & 255 > colour & 255);
    }
    #[test]
    fn lens_bends_edges_without_warping_ink() {
        let mut p = Profile {
            bounds: [0, 0, 320, 128],
            dock: false,
            radius: 16,
            blur: 19,
            lens: 34,
            shine: 28,
            density: 75,
            saturation: 62,
            wash: 50,
            base: 0x101010,
            light: 0xffffff,
            tint: 0xd9d9d9,
        };
        let scene = (0..128 * 320)
            .map(|i| {
                if (i % 320) % 31 < 13 {
                    0x101010
                } else {
                    0xdcdcdc
                }
            })
            .collect::<Vec<_>>();
        let bent = refract(p, &scene);
        assert_eq!(bent[0], 0);
        p.lens = 0;
        let plain = refract(p, &scene);
        assert!(
            (1..25).any(|x| (bent[320 * 60 + x] & 255).abs_diff(plain[320 * 60 + x] & 255) > 28)
        );
        let mut ink = vec![0; scene.len()];
        let mut out = ink.clone();
        let marker = 320 * 53 + 61;
        ink[marker] = 0xfff8eded;
        composite(&ink, &bent, &mut out);
        let before = out.clone();
        p.lens = 34;
        control_lens(
            p,
            [40, 32, 175, 60, 14],
            (70, 50),
            Pulse::default(),
            &bent,
            &ink,
            &mut out,
        );
        assert_eq!(out[marker], ink[marker]);
        assert_eq!(out[320 * 24 + 40], before[320 * 24 + 40]);
        assert_ne!(before, out);
    }
    #[test]
    fn optical_controls_preserve_hit_targets() {
        use crate::{
            paint::Canvas,
            ui::{dims, draw_layer, State},
        };
        crate::paint::start();
        let mut state = State::new(true, (1920, 1080));
        state.cfg.set("glass", true);
        state.live.volume = 65;
        state.light = 55;
        for view in [
            "quick",
            "start",
            "search",
            "notes",
            "Liquid Glass",
            "Taskbar",
            "island",
            "bar",
            "wifi",
            "bt",
            "mixer",
            "clip",
            "tools",
            "Language",
            "tray",
        ] {
            state.panel = view.into();
            let (w, h) = dims(view, &state);
            let optics = Canvas::new(w, h);
            let plain = Canvas::new(w, h);
            let hits = |g: &Canvas, on| {
                draw_layer(g, &state, view, (76, 45), on)
                    .into_iter()
                    .map(|h| (h.action, h.x, h.y, h.w, h.h))
                    .collect::<Vec<_>>()
            };
            assert_eq!(hits(&plain, false), hits(&optics, true), "{view}");
            assert!(plain.lenses.borrow().is_empty() && plain.knobs.borrow().is_empty());
            if view == "Liquid Glass" {
                assert!(optics.knobs.borrow().iter().any(|k| k.toggle));
            }
            if view == "quick" {
                assert!(optics.knobs.borrow().len() >= 3 && optics.lenses.borrow().len() >= 8);
            }
        }
    }
    #[test]
    fn settings_share_one_surface() {
        crate::paint::start();
        let mut state = crate::ui::State::new(true, (1920, 1080));
        state.panel = "Liquid Glass".into();
        state.cfg.set("settings", true);
        for glass in [false, true] {
            state.cfg.set("glass", glass);
            let mut canvas = crate::paint::Canvas::new(892, 622);
            crate::ui::draw_panel(&mut canvas, &state, "Liquid Glass", (-1, -1), glass);
            let at = |x: usize| canvas.data[540 * 892 + x];
            assert_eq!(at(202), at(228));
            if glass {
                assert_eq!(at(202), 0);
                let mut p = Profile::from(&state.cfg, "Liquid Glass", [0, 0, 893, 623]);
                p.blur = 19;
                let scene = refract(p, &vec![0x224466; 893 * 623]);
                for row in scene.as_chunks::<893>().0.iter().skip(55).take(510) {
                    assert!(row[55..838].iter().all(|px| px >> 24 == 255));
                }
            }
        }
    }
    #[test]
    fn premultiplied_ink() {
        let mut out = [0; 3];
        composite(
            &[0x80808080, 0xff00ffff, 0xffffffff],
            &[0xff808080, 0xff909090, 0],
            &mut out,
        );
        assert_eq!(out, [0xffbfbfbf, 0xff00ffff, 0]);
    }
}
