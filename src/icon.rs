//! Generates the 32x32 application/tray icon at runtime (disc + three level bars).
use crate::theme;

pub const SIZE: u32 = 32;

pub fn rgba(running: bool) -> Vec<u8> {
    let pal = theme::p();
    let col = if running { pal.accent } else { pal.warn };
    let (r, g, b) = (col.r(), col.g(), col.b());
    let (w, h) = (SIZE, SIZE);
    let mut out = vec![0u8; (w * h * 4) as usize];
    let bars: [(f32, f32, f32); 3] = [(10.5, 4.0, 14.0), (16.0, 4.0, 9.0), (21.5, 4.0, 12.0)];
    for y in 0..h {
        for x in 0..w {
            let px = ((y * w + x) * 4) as usize;
            let dx = x as f32 + 0.5 - 16.0;
            let dy = y as f32 + 0.5 - 16.0;
            let d = (dx * dx + dy * dy).sqrt();
            if d <= 15.0 {
                let a = if d > 14.0 { ((15.0 - d).clamp(0.0, 1.0) * 255.0) as u8 } else { 255 };
                out[px] = r; out[px + 1] = g; out[px + 2] = b; out[px + 3] = a;
                for (bx, bw, top) in bars {
                    if (x as f32 + 0.5 - bx).abs() <= bw / 2.0 && y as f32 + 0.5 >= top && y as f32 + 0.5 <= 24.0 {
                        out[px] = 255; out[px + 1] = 255; out[px + 2] = 255;
                    }
                }
            }
        }
    }
    out
}
