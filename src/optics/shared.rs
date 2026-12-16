#[repr(C)]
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
