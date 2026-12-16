//! Interaction on the material plane, independent of glyph rasterization.
use super::{mix, sample, surface, Profile};
use crate::{paint::Knob, ui::Hit};
use std::time::Instant;

#[derive(Default, Copy, Clone)]
pub struct Pulse {
    pub point: (i32, i32),
    pub energy: f32,
    pub spread: f32,
    pub previous: Option<(i32, i32)>,
    pub travel: f32,
}
#[derive(Default)]
pub struct Touch {
    down: Option<Instant>,
    up: Option<Instant>,
    pos: (i32, i32),
    previous: Option<(i32, i32)>,
}
impl Touch {
    pub fn down(&mut self, pos: (i32, i32), hit: &Hit, ink: Option<&crate::paint::Canvas>) {
        self.down = Some(Instant::now());
        self.up = None;
        self.pos = pos;
        self.previous = ink.and_then(|g| {
            g.knobs
                .borrow()
                .iter()
                .find(|k| k.toggle && hit.contains(k.x, k.y))
                .map(|k| (k.x, k.y))
        });
    }
    pub fn drag(&mut self, x: i32, y: i32) {
        if self.up.is_none() {
            self.pos = (x, y)
        }
    }
    pub fn up(&mut self) {
        if self.down.is_some() && self.up.is_none() {
            self.up = Some(Instant::now())
        }
    }
    pub fn frame(&mut self, speed: i32) -> (Pulse, bool) {
        let Some(down) = self.down else {
            return Default::default();
        };
        let scale = 100. / speed.clamp(1, 180) as f32;
        let age = down.elapsed().as_secs_f32() * scale;
        let released = self.up.map(|i| i.elapsed().as_secs_f32() * scale);
        if speed == 0 || released.is_some_and(|t| t >= 0.40) {
            *self = Self::default();
            return Default::default();
        }
        self.evaluate(age, released)
    }
    pub(super) fn evaluate(&self, age: f32, released: Option<f32>) -> (Pulse, bool) {
        let t = released.unwrap_or(0.);
        let arise = 1. - (-age * 29.).exp() * (age * 24.).cos();
        let settle = 1. - (-24. * t).exp() * ((19. * t).cos() + 0.45 * (19. * t).sin());
        let decay = (1. + 16. * t) * (-16. * t).exp();
        (
            Pulse {
                point: self.pos,
                energy: arise * decay,
                spread: (age * 3.5).min(1.),
                previous: self.previous,
                travel: settle,
            },
            released.is_some() || age < 0.30,
        )
    }
}
impl Pulse {
    pub fn lift(self, x: i32, y: i32, w: i32, h: i32) -> f32 {
        if self.energy == 0. {
            return 0.;
        }
        let (mx, my) = self.point;
        let dx = (x - mx).max(mx - x - w).max(0) as f32;
        let dy = (y - my).max(my - y - h).max(0) as f32;
        self.energy * (1. - (dx * dx + dy * dy) / 3025.).max(0.).powi(3)
    }
    // Light spreads through the substrate, including the space between buttons.
    pub fn light(self, p: Profile, ink: &[u32], out: &mut [u32]) {
        if self.energy <= 0. || p.shine == 0 {
            return;
        }
        let [_, _, w, h] = p.bounds;
        let (x, y) = self.point;
        let r = 52. + 110. * self.spread;
        let span = r as i32;
        for j in (y - span).max(0)..(y + span).min(h) {
            for i in (x - span).max(0)..(x + span).min(w) {
                let idx = (j * w + i) as usize;
                if out[idx] >> 24 != 255 {
                    continue;
                }
                let d = ((i - x).pow(2) + (j - y).pow(2)) as f32 / (r * r);
                let free = 1. - (ink[idx] >> 24) as f32 / 255.;
                let glow = (1. - d).max(0.).powi(3) * free * self.energy * p.shine as f32 * 1.72;
                out[idx] = mix(out[idx], 0xff000000 | p.light, glow.min(118.) as u32);
            }
        }
    }
}

// Read the already drawn rail through a small, independent convex lens.
// Snapshot just its footprint. In-place sampling would smear the right edge.
pub(super) fn knob(p: Profile, k: Knob, pulse: Pulse, out: &mut [u32]) {
    let [_, _, w, h] = p.bounds;
    let (mut x, y) = (k.x as f32, k.y as f32);
    let r = k.r as f32;
    if k.toggle {
        if let Some((old, row)) = pulse.previous {
            if k.y == row && (k.x - old).abs() <= 25 {
                x = old as f32 + (x - old as f32) * pulse.travel
            }
        }
    }
    let lift = if k.toggle
        && pulse
            .previous
            .is_some_and(|(a, b)| b == k.y && (k.x - a).abs() < 26)
    {
        pulse.energy
    } else {
        pulse.lift(k.x - k.r, k.y - k.r, 2 * k.r, 2 * k.r)
    };
    let hh = r * (1. + lift * if k.toggle { 0.15 } else { 0.32 });
    let hw = hh * (if k.toggle { 1.03 } else { 1.28 } + 0.21 * lift);
    let (x0, y0) = (
        ((x - hw - 6.).floor() as i32).max(0),
        ((y - hh - 5.).floor() as i32).max(0),
    );
    let (x1, y1) = (
        ((x + hw + 6.).ceil() as i32).min(w),
        ((y + hh + 7.).ceil() as i32).min(h),
    );
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let (sw, sh) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let mut tile = Vec::with_capacity(sw * sh);
    for j in y0..y1 {
        tile.extend_from_slice(&out[(j * w + x0) as usize..(j * w + x1) as usize]);
    }
    let shine = p.shine as f32;
    let power = (p.lens as f32 / 100.).sqrt();
    for j in y0..y1 {
        for i in x0..x1 {
            let at = (j * w + i) as usize;
            if out[at] >> 24 != 255 {
                continue;
            }
            let dx = i as f32 + 0.5 - x;
            let dy = j as f32 + 0.5 - y;
            let (d, nx, ny) = surface(dx, dy, hw, hh, hh);
            let shade = (1. + (d + ny * 1.55) / 5.).clamp(0., 1.);
            let under = mix(out[at], 0xff000000, (shade * shade * 99.) as u32);
            if d < -0.5 {
                out[at] = under;
                continue;
            }
            let edge = (1. - d / hh).clamp(0., 1.);
            let bend = power * (0.19 + 2.45 * edge.powi(4));
            let (sx, sy) = (dx * (1. - bend), dy * (1. - bend));
            let transmitted = sample(
                &tile,
                sw,
                sh,
                x + sx - x0 as f32 - 0.5,
                y + sy - y0 as f32 - 0.5,
            );
            let dye = if k.toggle { 186. } else { 181. };
            let body = mix(
                transmitted,
                0xff000000 | k.color,
                (dye * (1. - 0.84 * lift) * (1. - edge.powi(4))) as u32,
            );
            let rim = (1.61 - d).clamp(0., 1.);
            let spec = (nx * 0.56 + ny * 0.83 + dx / hw * 0.35)
                .abs()
                .min(1.)
                .powi(3);
            let bright = shine
                * ((2.6 + 5.9 * spec) * rim + edge.powi(4) * (0.5 + spec) + 0.4 * (1. - dy / hh));
            let col = mix(body, 0xff000000 | p.light, bright.min(242.) as u32);
            out[at] = mix(under, col, ((d + 0.5) * 256.).clamp(0., 256.) as u32);
        }
    }
}

// Keep the real window still so the worker can sample from the very first
// frame. A damped stretch of the optical image settles exactly at native size.
pub fn reveal(out: &mut [u32], w: i32, h: i32, t: f32, top: bool) {
    if t >= 1. {
        return;
    }
    let f = (1. - t).powi(3) * (t * 5.7).cos();
    if f.abs() < 0.008 {
        return;
    }
    let raw = out.to_vec();
    let ax = w as f32 * 0.5;
    let ay = if top { 0. } else { h as f32 };
    let dx = 1. + f * if top { 0.14 } else { 0.057 };
    let dy = 1. + f * if top { 0.40 } else { 0.089 };
    for j in 0..h {
        let y = ay + (j as f32 - ay) * dy;
        for i in 0..w {
            let x = ax + (i as f32 - ax) * dx;
            out[(j * w + i) as usize] = if x < 0. || y < 0. || x >= w as f32 || y >= h as f32 {
                0
            } else {
                sample(&raw, w as usize, h as usize, x, y)
            };
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn touch_at_rest_and_after_release() {
        let start = Instant::now();
        let mut touch = Touch {
            pos: (45, 52),
            down: Some(start - std::time::Duration::from_secs(2)),
            ..Default::default()
        };
        let (p, anim) = touch.frame(100);
        assert!(!anim && p.lift(21, 40, 52, 22) > 0.99);
        assert_eq!(p.lift(140, 32, 55, 26), 0.);
        touch.up();
        assert!(touch.frame(100).1);
        touch.up = Some(start - std::time::Duration::from_secs(1));
        assert_eq!(touch.frame(100).0.energy, 0.);
        assert!(touch.down.is_none());
    }
    #[test]
    fn animation_settles_without_crop() {
        let src = vec![0xffaabbcc; 128 * 160];
        for top in [true, false] {
            let mut out = src.clone();
            reveal(&mut out, 128, 160, 1., top);
            assert_eq!(out, src);
            reveal(&mut out, 128, 160, 0., top);
            assert_eq!(out[0], 0);
            assert_eq!(out[80 * 128 + 60], 0xffaabbcc);
        }
    }
}
