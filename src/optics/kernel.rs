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
// Adjust incident light before applying the user's tint or compositing text.
fn vibrance(rgb: u32, luma: i32, saturation: i32) -> u32 {
    let channel = |v: i32| (luma + (((v - luma) * saturation) >> 8)).clamp(0, 255) as u32;
    channel((rgb >> 16 & 255) as i32) << 16
        | channel((rgb >> 8 & 255) as i32) << 8
        | channel((rgb & 255) as i32)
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
    // At the existing default, transmit the original chroma without boosting it.
    let saturation = if p.saturation <= 62 {
        p.saturation * 256 / 62
    } else {
        256 + (p.saturation - 62) * 256 / 38
    };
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
    let tint = mix(neutral(p.base), p.tint, 84);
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
                // One transmitted ray for all channels, including at the corner.
                // A second displaced sample would reproduce high contrast outlines.
                let sharp = edge_ray(bx, by);
                let clarity = curve * (2. - strength) * strength * 192.;
                rgb = mix(soft, sharp, clarity as u32);
                // The normal tips towards the viewer as the bevel flattens.
                // Two opposing light sources reflect at different angles.
                let nz = (1. - curve * curve).max(0.).sqrt();
                let fresnel = (1. - nz).powi(5);
                let along = (xx - hw) / hw * ny.abs() + (yy - hh) / hh * nx.abs();
                let top = (-(nx * 0.55 + ny * 0.83) - along * 0.29).clamp(0., 1.);
                let bottom = ((nx * 0.84 + ny * 0.54) + along * 0.31).clamp(0., 1.);
                let rim = (1. - d / 1.65).max(0.).powi(2);
                // One continuous falloff from the outer contour to the flat face.
                glint = (0.18 + top * top + bottom * bottom)
                    * (0.68 * fresnel + 3.25 * rim + 0.39 * curve.powi(3));
                transparency = 1. - 0.42 * curve * curve;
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
