use std::io::{self, Write};
use std::thread::sleep;
use std::time::Duration;

use donut_rust::{shade, write_frame, HEIGHT, SCREEN, WIDTH};

fn main() -> io::Result<()> {
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());

    // Clear the terminal once, like the original program.
    write!(out, "\x1b[2J")?;

    let mut a = 0.0f32;
    let mut b = 0.0f32;

    loop {
        let mut buf = [b' '; SCREEN];
        let mut z = [0.0f32; SCREEN];

        let mut j = 0.0f32;
        while j < 6.28 {
            let mut i = 0.0f32;
            while i < 6.28 {
                let c = i.sin();
                let d = j.cos();
                let e = a.sin();
                let f = j.sin();
                let g = a.cos();
                let h = d + 2.0;
                let inv_z = 1.0 / (c * h * e + f * g + 5.0);
                let l = i.cos();
                let m = b.cos();
                let n = b.sin();
                let t = c * h * g - f * e;

                let x = (40.0 + 30.0 * inv_z * (l * h * m - t * n)) as isize;
                let y = (12.0 + 15.0 * inv_z * (l * h * n + t * m)) as isize;

                // Bounds are checked before indexing, matching C's short-circuiting.
                if y > 0 && y < HEIGHT as isize && x > 0 && x < WIDTH as isize {
                    let o = x as usize + WIDTH * y as usize;
                    if inv_z > z[o] {
                        z[o] = inv_z;

                        let light = 8.0
                            * ((f * e - c * d * g) * m - c * d * e - f * g - l * d * n);
                        let index = if light > 0.0 { light as usize } else { 0 };
                        buf[o] = shade(index);
                    }
                }

                i += 0.02;
            }
            j += 0.07;
        }

        write!(out, "\x1b[H")?;

        write_frame(&mut out, &buf, || {
            a += 0.00004;
            b += 0.00002;
        })?;
        out.flush()?;

        sleep(Duration::from_millis(30));
    }
}
