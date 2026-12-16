//! Render the same two windows over a known moving pattern, without activating either.
use super::*;
use paint::Canvas;
use windows_sys::Win32::Graphics::Gdi::*;
pub fn pattern(g: &Canvas, phase: i32) {
    let palette = [0x132342, 0x5979df, 0xe38fb7, 0xea9b59, 0x385566, 0x317376];
    for y in 0..g.h {
        let code = y * 4;
        let c = blend(
            palette[(code / 580) as usize],
            palette[(code / 580 + 1) as usize],
            code % 580,
            580,
        );
        g.rect(0, y, g.w, 1, 0, c);
    }
    for i in -10..20 {
        let x = (i * 58 + phase) as f32;
        g.line([x, 0.], [x + 290., 580.], 13., 0x10213e);
        g.line([x + 19., 0.], [x + 309., 580.], 6., 0xfff6e2);
    }
}
unsafe fn wait(ms: u64) {
    let start = Instant::now();
    while start.elapsed().as_millis() < ms as u128 {
        let mut m: MSG = zeroed();
        while PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) != 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        std::thread::sleep(Duration::from_millis(6));
    }
}
unsafe fn sample(back: HWND, front: HWND, w: i32, h: i32) -> Canvas {
    let (x, y) = (136, 116);
    for j in (0..h).step_by(15) {
        for i in (0..w).step_by(15) {
            let probe = WindowFromPoint(POINT { x: x + i, y: y + j });
            assert!(probe == back || probe == front, "fixture obscured");
        }
    }
    let mut image = Canvas::new(w, h);
    let dc = GetDC(null_mut());
    let mem = CreateCompatibleDC(dc);
    let mut info: BITMAPINFO = zeroed();
    info.bmiHeader = BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: w,
        biHeight: -h,
        biPlanes: 1,
        biBitCount: 32,
        ..zeroed()
    };
    let mut bits = null_mut();
    let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    assert!(!bmp.is_null());
    let prev = SelectObject(mem, bmp);
    assert_ne!(BitBlt(mem, 0, 0, w, h, dc, x, y, SRCCOPY | CAPTUREBLT), 0);
    GdiFlush();
    copy_nonoverlapping(
        bits.cast::<u32>(),
        image.data.as_mut_ptr(),
        image.data.len(),
    );
    for p in &mut image.data {
        *p |= 0xff000000;
    }
    SelectObject(mem, prev);
    DeleteObject(bmp);
    DeleteDC(mem);
    ReleaseDC(null_mut(), dc);
    image
}
#[test]
#[ignore = "short visual check using an unobstructed area of the Windows desktop"]
fn refraction() {
    assert!(!shell::full(), "test requires an idle windowed desktop");
    unsafe {
        SetProcessDPIAware();
        let _ = RoInitialize(RO_INIT_SINGLETHREADED);
        paint::start();
        window::init();
        let engine = Engine::new().unwrap();
        let mut s = State::new(true, (1920, 1080));
        s.cfg.lang = 0;
        s.live.song.title = "Midnight".into();
        s.live.song.artist = "Sample".into();
        s.live.song.len = 241;
        s.live.song.pos = 87;
        s.live.song.playing = true;
        s.live.volume = 67;
        s.light = 70;
        s.radio = [Some(true), Some(false)];
        s.cfg.set("anim", 0);
        s.cfg.set("glass", true);
        let mut back = Window::new("optical-grid", false);
        let mut front = Window::new("optical-test", false);
        let k = "quick";
        s.panel = k.into();
        let (w, h) = dims(k, &s);
        back.render(&s, None, "calibration", [100, 80, 590, 580]);
        front.hot = (80, 25);
        front.render(&s, Some(&engine), k, [152, 132, w, h]);
        assert!(!front.fault);
        wait(150);
        let background = back.h;
        let frame = |front: &mut Window, s: &State| {
            for _ in 0..15 {
                wait(40);
                front.render(s, Some(&engine), k, [152, 132, w, h]);
                if front.lens.as_ref().is_some_and(|l| !l.pixels.is_empty()) {
                    break;
                }
            }
            let shot = sample(background, front.h, w + 32, h + 32);
            let ink = Canvas::new(w, h);
            draw_layer(&ink, s, k, front.hot, true);
            let mut opaque = Canvas::new(w, h);
            let lens = front.lens.as_ref().expect("filter unsupported");
            assert!(!lens.pixels.is_empty(), "no samples");
            lens.paint(&ink, &mut opaque.data, front.hot, Default::default());
            shot.blit(&opaque, 16, 16);
            shot
        };
        let a = frame(&mut front, &s);
        let stable = front.lens.as_ref().unwrap().pixels.clone();
        let same_backdrop = |front: &Window| {
            let pixels = &front.lens.as_ref().unwrap().pixels;
            let diff = stable.iter().zip(pixels).filter(|(a, b)| a != b).count();
            println!("Unchanged background: {diff} changed pixels");
            assert!(
                diff < stable.len() / 100,
                "surface sampled its own ink or neighbouring panel"
            );
        };
        wait(320);
        front.render(&s, Some(&engine), k, [152, 132, w, h]);
        same_backdrop(&front);
        // A second independent surface may start and stop while the first remains live.
        let mut pill = Window::new("optical-test", false);
        s.cfg.set("island", true);
        s.signal = "Yozakura".to_string();
        for _ in 0..8 {
            pill.render(&s, Some(&engine), "island", [190, 186, 254, 34]);
            wait(40);
        }
        assert!(pill.lens.as_ref().is_some_and(|l| !l.pixels.is_empty()));
        for expanded in [true, false, true, false] {
            s.expanded = expanded;
            s.island_motion.value = if expanded { 1. } else { 0. };
            let (iw, ih) = dims("island", &s);
            for _ in 0..5 {
                pill.render(&s, Some(&engine), "island", [330 - iw / 2, 186, iw, ih]);
                let live = &pill.lens.as_ref().unwrap().pixels;
                assert_eq!(
                    live.len(),
                    (iw * ih) as usize,
                    "island lost glass on resize"
                );
                assert_eq!(live[live.len() / 2 + iw as usize / 2] >> 24, 255);
                assert!(pill.pane.is_none());
                wait(30);
            }
        }
        println!("Dynamic Island retained glass through four size changes");
        let mut mode = 777;
        assert_ne!(GetWindowDisplayAffinity(pill.h, &mut mode), 0);
        assert_eq!(mode, WDA_NONE);
        front.render(&s, Some(&engine), k, [152, 132, w, h]);
        same_backdrop(&front);
        pill.hide();
        s.signal.clear();
        s.cursor = 28;
        back.dirty = true;
        back.render(&s, None, "calibration", [100, 80, 590, 580]);
        wait(250);
        let b = frame(&mut front, &s);
        // Use the real capture path over our synthetic pattern. No desktop data saved.
        wait(150);
        let mut mode = 777;
        assert_ne!(GetWindowDisplayAffinity(front.h, &mut mode), 0);
        assert_eq!(mode, WDA_NONE);
        let captured = sample(back.h, front.h, w + 32, h + 32);
        let error = b
            .data
            .iter()
            .zip(&captured.data)
            .map(|(a, b)| (a & 255).abs_diff(b & 255) as u64)
            .sum::<u64>() as f64
            / b.data.len() as f64;
        println!("Screenshot mean channel error {error:.2}");
        assert!(error < 6.);
        assert_eq!(mode, WDA_NONE);
        s.cfg.set("lens", 0);
        front.dirty = true;
        front.render(&s, Some(&engine), k, [152, 132, w, h]);
        wait(355);
        let mut aff = 777;
        let ok = GetWindowDisplayAffinity(front.h, &mut aff);
        println!(
            "affinity {ok} {aff} in_front={} pane={} fail={}",
            WindowFromPoint(POINT { x: 220, y: 230 }) == front.h,
            front.pane.is_some(),
            front.fault
        );
        let flat = sample(back.h, front.h, w + 32, h + 32);
        assert!(ok != 0 && aff == 0 && front.lens.is_none() && !front.fault);
        for enabled in [false, true, false, true] {
            s.cfg.set("glass", enabled);
            s.cfg.set("lens", 34);
            front.render(&s, Some(&engine), k, [152, 132, w, h]);
            if enabled {
                wait(220);
                front.render(&s, Some(&engine), k, [152, 132, w, h]);
                assert!(front.lens.as_ref().is_some_and(|l| !l.pixels.is_empty()));
            } else {
                assert!(front.lens.is_none());
            }
            assert!(front.pane.is_none());
        }
        front.hide();
        back.hide();
        for (frame, name) in [(&a, "grid-a"), (&b, "grid-b"), (&flat, "grid-flat")] {
            frame.export(name).unwrap();
        }
        let delta = |a: &Canvas, b: &Canvas, left: i32, right: i32| {
            let mut sum = 0;
            let mut n = 0;
            for x in left..=right {
                for y in 54..h - 30 {
                    let i = (y * a.w + x) as usize;
                    sum += ((a.data[i] >> 8) & 255).abs_diff((b.data[i] >> 8) & 255);
                    n += 1
                }
            }
            sum as f32 / n as f32
        };
        println!(
            "Moving background {}  Lens response {}  Centre change {}",
            delta(&a, &b, 19, 30),
            delta(&b, &flat, 19, 30),
            delta(&b, &flat, 180, 240)
        );
        assert!(delta(&a, &b, 19, 30) > 5.0);
    }
}
