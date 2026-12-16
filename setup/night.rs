use super::paint::Canvas;

// The left panel is drawn locally at the window's DPI.
pub fn illustration() -> Canvas {
    let mut g = Canvas::new(258, 432);
    let mut seed = 773u32;
    let mut rnd = |n: u32| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) % n
    };
    for y in 0..432 {
        for x in 0..258 {
            let d = ((x as f32 - 145.).powi(2) + (y as f32 - 157.).powi(2)).sqrt();
            let glow = (-d * d / 11000.).exp();
            let sky = if y < 288 {
                y as f32 / 288.
            } else {
                1. - (y - 288) as f32 / 144.
            };
            let t = sky.powf(1.75);
            let grain = rnd(6) as f32 - 3.;
            let color = |a: f32, b: f32, c: f32| {
                (a + (b - a) * t + c * glow + grain).clamp(0., 255.) as u32
            };
            g.data[y * 258 + x] = 0xff000000
                | color(25., 246., 41.) << 16
                | color(19., 145., 14.) << 8
                | color(46., 167., 15.);
        }
    }
    for _ in 0..90 {
        g.rect(rnd(258) as i32, rnd(193) as i32, 1, 1, 0, 0xafffe6e9)
    }
    g.rect(97, 109, 96, 96, 48, 0xffe6d8);
    for _ in 0..19 {
        let y = 171 + rnd(58) as i32;
        g.rect(
            rnd(280) as i32 - 88,
            y,
            32 + rnd(142) as i32,
            1 + rnd(3) as i32,
            1,
            0x44f7abbc,
        );
    }
    g.poly(
        &[
            [0., 273.],
            [70., 241.],
            [107., 219.],
            [127., 202.],
            [134., 202.],
            [140., 200.],
            [151., 201.],
            [177., 221.],
            [209., 239.],
            [258., 254.],
            [258., 292.],
            [0., 292.],
        ],
        0x684568,
    );
    g.poly(
        &[
            [89., 230.],
            [109., 217.],
            [127., 202.],
            [134., 202.],
            [140., 200.],
            [151., 201.],
            [178., 222.],
            [165., 216.],
            [170., 222.],
            [149., 211.],
            [154., 219.],
            [140., 211.],
            [128., 222.],
            [132., 211.],
            [110., 227.],
            [117., 218.],
        ],
        0xf8b0be,
    );
    g.poly(
        &[
            [0., 226.],
            [54., 249.],
            [80., 254.],
            [127., 273.],
            [188., 250.],
            [219., 245.],
            [258., 219.],
            [258., 289.],
            [0., 289.],
        ],
        0x422f54,
    );
    for x in 0..258 {
        let dy = (x as f32 - 132.).abs() / 4.;
        let y = 283 - (dy * (1. + (x as f32 / 24.).sin() * 0.22)) as i32 - rnd(9) as i32;
        g.rect(x, y, 1, 290 - y, 0, 0x241e39);
        if rnd(4) == 0 {
            g.rect(x, y + 3 + rnd(7) as i32, 2, 1, 0, 0xffbb95)
        }
    }
    for _ in 0..350 {
        let y = rnd(138) as i32;
        let x = rnd(260) as i32 - 6;
        g.rect(
            x,
            290 + y,
            3 + rnd(19) as i32,
            1,
            0,
            if (x - 140).abs() < 9 + y / 4 {
                0x98ffd3bb
            } else {
                0x40402950
            },
        );
    }
    g.poly(
        &[
            [0., 309.],
            [56., 332.],
            [75., 347.],
            [132., 362.],
            [74., 367.],
            [0., 375.],
        ],
        0x211831,
    );
    g.poly(
        &[
            [258., 332.],
            [224., 351.],
            [201., 354.],
            [183., 380.],
            [99., 396.],
            [0., 381.],
            [0., 432.],
            [258., 432.],
        ],
        0x171327,
    );
    for (x, y) in [(0, 359), (24, 385), (50, 398), (203, 421), (247, 391)] {
        for _ in 0..32 {
            g.flower(
                x + rnd(60) as i32 - 30,
                y + rnd(42) as i32,
                2 + rnd(5) as i32,
                [0x412039, 0x63334c, 0x26182f][rnd(3) as usize],
            )
        }
    }
    g.poly(
        &[
            [0., 6.],
            [44., 30.],
            [123., 36.],
            [174., 14.],
            [145., 33.],
            [114., 43.],
            [55., 45.],
            [83., 62.],
            [133., 82.],
            [77., 68.],
            [0., 35.],
        ],
        0x20132a,
    );
    for (x, y, n) in [
        (6, 27, 42),
        (39, 50, 33),
        (68, 36, 22),
        (93, 70, 21),
        (124, 39, 13),
        (157, 25, 11),
        (20, 91, 16),
    ] {
        g.line(
            [x as f32, y as f32],
            [x as f32 - 32., y as f32 - 24.],
            3.,
            0x27142d,
        );
        for _ in 0..n {
            let (cx, cy) = (x + rnd(61) as i32 - 30, y + rnd(42) as i32 - 21);
            g.flower(
                cx,
                cy,
                3 + rnd(8) as i32,
                [0x74324f, 0xae4d73, 0xde7e99, 0xffb5c6, 0xffd0d5][rnd(5) as usize],
            );
            g.rect(cx - 1, cy - 1, 2, 2, 1, 0xffcfac);
        }
    }
    for _ in 0..29 {
        let (x, y) = (rnd(249) as f32, rnd(302) as f32 + 62.);
        g.poly(
            &[[x, y], [x + 5., y - 2.], [x + 4., y + 1.], [x + 1., y + 2.]],
            0xddffacc5,
        );
    }
    g
}
