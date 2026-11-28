use std::io::{self, Write};
use std::thread::sleep;
use std::time::Duration;

use crate::cli::Config;
use crate::theme::LEVELS;

pub const WIDTH: usize = 80;
pub const HEIGHT: usize = 22;
pub const SCREEN: usize = WIDTH * HEIGHT;

fn shade_index(raw: isize, invert: bool) -> usize {
    let clamped = raw.clamp(0, LEVELS as isize - 1) as usize;
    if invert {
        LEVELS - 1 - clamped
    } else {
        clamped
    }
}

fn frame_duration(config: &Config, no_math: bool) -> Duration {
    let fps = config.fps.unwrap_or(if no_math { 60 } else { 30 });
    Duration::from_micros(1_000_000 / fps as u64)
}

/// Write a frame, emitting ANSI colour only when the brightness level changes.
fn write_frame(
    out: &mut dyn Write,
    chars: &[u8; SCREEN],
    levels: &[u8; SCREEN],
    config: &Config,
) -> io::Result<()> {
    let mut previous: Option<usize> = None;

    for k in 0..=SCREEN {
        if k % WIDTH == 0 {
            if config.color {
                out.write_all(b"\x1b[0m")?;
            }
            out.write_all(b"\n")?;
            previous = None;
            continue;
        }

        let ch = chars[k];
        if config.color {
            if ch == b' ' {
                if previous.is_some() {
                    out.write_all(b"\x1b[0m")?;
                    previous = None;
                }
            } else {
                let index = levels[k] as usize;
                if previous != Some(index) {
                    let [r, g, b] = config.theme.colors[index];
                    write!(out, "\x1b[38;2;{r};{g};{b}m")?;
                    previous = Some(index);
                }
            }
        }

        out.write_all(&chars[k..k + 1])?;
    }

    if config.color {
        out.write_all(b"\x1b[0m")?;
    }
    Ok(())
}

/// Floating-point renderer using `f32` trigonometry.
pub fn render_float(config: &Config, out: &mut dyn Write) -> io::Result<()> {
    let mut a = 0.0f32;
    let mut b = 0.0f32;
    let ticks = (SCREEN + 1) as f32;

    write!(out, "\x1b[2J")?;

    loop {
        let mut chars = [b' '; SCREEN];
        let mut levels = [0u8; SCREEN];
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

                if y > 0 && y < HEIGHT as isize && x > 0 && x < WIDTH as isize {
                    let o = x as usize + WIDTH * y as usize;
                    if inv_z > z[o] {
                        z[o] = inv_z;

                        let light = 8.0
                            * ((f * e - c * d * g) * m - c * d * e - f * g - l * d * n);
                        let raw = if light > 0.0 { light as isize } else { 0 };
                        let index = shade_index(raw, config.invert);
                        chars[o] = config.theme.chars[index];
                        levels[o] = index as u8;
                    }
                }

                i += 0.02;
            }
            j += 0.07;
        }

        write!(out, "\x1b[H")?;
        write_frame(out, &chars, &levels, config)?;
        out.flush()?;

        // The original advanced the angles once per printed slot (1761 times).
        a += 0.00004 * config.speed * ticks;
        b += 0.00002 * config.speed * ticks;

        sleep(frame_duration(config, false));
    }
}

/// Fixed-point rotation + normalization, equivalent to the classic macro:
///
/// ```text
/// _=x; x -= mul*y>>shift; y += mul*_>>shift;
/// _ = 3145728-x*x-y*y>>11; x = x*_>>10; y = y*_>>10;
/// ```
macro_rules! rotate {
    ($mul:expr, $shift:expr, $x:ident, $y:ident) => {{
        let mul: i32 = $mul;
        let old_x = $x;
        $x = $x.wrapping_sub((mul.wrapping_mul($y)) >> $shift);
        $y = $y.wrapping_add((mul.wrapping_mul(old_x)) >> $shift);

        let scale = (3_145_728i32
            .wrapping_sub($x.wrapping_mul($x))
            .wrapping_sub($y.wrapping_mul($y)))
            >> 11;
        $x = $x.wrapping_mul(scale) >> 10;
        $y = $y.wrapping_mul(scale) >> 10;
    }};
}

/// Fixed-point renderer with no floating-point math or math library.
pub fn render_fixed(config: &Config, out: &mut dyn Write) -> io::Result<()> {
    let mut s_a = 1024i32;
    let mut c_a = 0i32;
    let mut s_b = 1024i32;
    let mut c_b = 0i32;

    let mul_i = (5.0 * config.speed).round() as i32;
    let mul_j = (9.0 * config.speed).round() as i32;
    let mul_a = (5.0 * config.speed).round() as i32;
    let mul_b = (5.0 * config.speed).round() as i32;

    loop {
        let mut chars = [b' '; SCREEN];
        let mut levels = [0u8; SCREEN];
        let mut z = [127i8; SCREEN];

        let mut s_j = 0i32;
        let mut c_j = 1024i32;

        for _ in 0..90 {
            let mut s_i = 0i32;
            let mut c_i = 1024i32;

            for _ in 0..324 {
                const R1: i32 = 1;
                const R2: i32 = 2048;
                const K2: i32 = 5120 * 1024;

                let x0 = R1 * c_j + R2;
                let x1 = (c_i * x0) >> 10;
                let x2 = (c_a * s_j) >> 10;
                let x3 = (s_i * x0) >> 10;
                let x4 = R1 * x2 - ((s_a * x3) >> 10);
                let x5 = (s_a * s_j) >> 10;
                let x6 = K2 + R1 * 1024 * x5 + c_a * x3;
                let x7 = (c_j * s_i) >> 10;

                let x = 40 + 30 * (c_b * x1 - s_b * x4) / x6;
                let y = 12 + 15 * (c_b * x4 + s_b * x1) / x6;

                let light_sum = (-c_a).wrapping_mul(x7)
                    - c_b.wrapping_mul(((-s_a).wrapping_mul(x7) >> 10).wrapping_add(x2))
                    - c_i.wrapping_mul(c_j.wrapping_mul(s_b) >> 10);
                let n = ((light_sum >> 10).wrapping_sub(x5)) >> 7;

                if y > 0 && y < HEIGHT as i32 && x > 0 && x < WIDTH as i32 {
                    let o = (x + WIDTH as i32 * y) as usize;
                    let zz = ((x6 - K2) >> 15) as i8;
                    if zz < z[o] {
                        z[o] = zz;
                        let index = shade_index(n as isize, config.invert);
                        chars[o] = config.theme.chars[index];
                        levels[o] = index as u8;
                    }
                }

                rotate!(mul_i, 8, c_i, s_i);
            }
            rotate!(mul_j, 7, c_j, s_j);
        }

        write_frame(out, &chars, &levels, config)?;
        out.flush()?;

        rotate!(mul_a, 7, c_a, s_a);
        rotate!(mul_b, 8, c_b, s_b);

        sleep(frame_duration(config, true));
        write!(out, "\x1b[23A")?;
        out.flush()?;
    }
}
