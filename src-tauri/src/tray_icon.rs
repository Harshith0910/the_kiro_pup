use tauri::image::Image;

/// Procedurally renders a 32x32 RGBA Kiro puppy head icon so no binary asset is needed at runtime.
pub fn build_tray_icon() -> Image<'static> {
    let size: u32 = 32;
    let mut buf = vec![0u8; (size * size * 4) as usize];

    let blend = |buf: &mut [u8], x: u32, y: u32, rgb: [u8; 3], a: f32| {
        if x >= size || y >= size || a <= 0.0 {
            return;
        }
        let a = a.clamp(0.0, 1.0);
        let idx = ((y * size + x) * 4) as usize;
        let dst_a = buf[idx + 3] as f32 / 255.0;
        let out_a = a + dst_a * (1.0 - a);
        if out_a <= 0.0 {
            return;
        }
        for c in 0..3 {
            let src = rgb[c] as f32 / 255.0;
            let dst = buf[idx + c] as f32 / 255.0;
            let out = (src * a + dst * dst_a * (1.0 - a)) / out_a;
            buf[idx + c] = (out * 255.0).round().clamp(0.0, 255.0) as u8;
        }
        buf[idx + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
    };

    let draw_ellipse = |buf: &mut [u8], cx: f32, cy: f32, rx: f32, ry: f32, rgb: [u8; 3]| {
        for y in 0..size {
            for x in 0..size {
                let dx = (x as f32 + 0.5 - cx) / rx;
                let dy = (y as f32 + 0.5 - cy) / ry;
                let dist = (dx * dx + dy * dy).sqrt();
                let aa = ((1.0 - dist) * rx.min(ry)).clamp(0.0, 1.0);
                if aa > 0.0 {
                    blend(buf, x, y, rgb, aa);
                }
            }
        }
    };

    let ear_dark = [181, 104, 52];
    let ear_warm = [200, 122, 69];
    let cream = [255, 244, 224];
    let dark = [61, 43, 31];
    let blush = [255, 154, 162];
    let collar = [14, 165, 233];
    let drop_blue = [125, 211, 252];
    let white = [255, 255, 255];

    // Floppy ears
    draw_ellipse(&mut buf, 6.2, 16.5, 4.4, 7.6, ear_dark);
    draw_ellipse(&mut buf, 25.8, 16.5, 4.4, 7.6, ear_warm);

    // Chubby head
    draw_ellipse(&mut buf, 16.0, 16.2, 10.6, 10.2, cream);

    // Warm patch around left eye
    draw_ellipse(&mut buf, 11.4, 14.2, 3.6, 3.9, [217, 139, 82]);

    // Collar band & water-drop tag
    draw_ellipse(&mut buf, 16.0, 26.2, 7.4, 2.3, collar);
    draw_ellipse(&mut buf, 16.0, 28.2, 2.4, 2.7, drop_blue);

    // Blush cheeks
    draw_ellipse(&mut buf, 9.6, 19.2, 2.1, 1.3, blush);
    draw_ellipse(&mut buf, 22.4, 19.2, 2.1, 1.3, blush);

    // Glossy eyes
    draw_ellipse(&mut buf, 11.6, 14.6, 2.0, 2.1, dark);
    draw_ellipse(&mut buf, 20.4, 14.6, 2.0, 2.1, dark);
    draw_ellipse(&mut buf, 11.0, 13.9, 0.75, 0.75, white);
    draw_ellipse(&mut buf, 19.8, 13.9, 0.75, 0.75, white);

    // Espresso nose
    draw_ellipse(&mut buf, 16.0, 18.8, 2.1, 1.5, dark);

    Image::new_owned(buf, size, size)
}
