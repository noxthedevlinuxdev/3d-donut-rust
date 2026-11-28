use std::io::{self, Write};
use std::thread::sleep;
use std::time::Duration;

use donut_rust::{shade, write_frame, HEIGHT, SCREEN, WIDTH};

/// Fixed-point rotation + normalization, equivalent to the C macro:
///
/// ```c
/// #define R(mul,shift,x,y) \
///   _=x; x -= mul*y>>shift; y += mul*_>>shift; \
///   _ = 3145728-x*x-y*y>>11; x = x*_>>10; y = y*_>>10;
/// ```
macro_rules! rotate {
    ($mul:expr, $shift:expr, $x:ident, $y:ident) => {{
        let mul = $mul as i32;
        let old_x = $x;
        $x = $x.wrapping_sub((mul.wrapping_mul($y)) >> $shift);
        $y = $y.wrapping_add((mul.wrapping_mul(old_x)) >> $shift);

        // C: 3145728 - x*x - y*y >> 11  (the shift applies to the whole difference)
        let scale = (3_145_728i32
            .wrapping_sub($x.wrapping_mul($x))
            .wrapping_sub($y.wrapping_mul($y)))
            >> 11;
        $x = $x.wrapping_mul(scale) >> 10;
        $y = $y.wrapping_mul(scale) >> 10;
    }};
}

fn main() -> io::Result<()> {
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());

    let mut s_a = 1024i32;
    let mut c_a = 0i32;
    let mut s_b = 1024i32;
    let mut c_b = 0i32;

    loop {
        let mut buf = [b' '; SCREEN];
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

                // (-cA*x7 - cB*((-sA*x7>>10) + x2) - ci*(cj*sB >> 10) >> 10) - x5 >> 7
                let light_sum = (-c_a).wrapping_mul(x7)
                    - c_b.wrapping_mul(((-s_a).wrapping_mul(x7) >> 10).wrapping_add(x2))
                    - c_i.wrapping_mul(c_j.wrapping_mul(s_b) >> 10);
                let n = ((light_sum >> 10).wrapping_sub(x5)) >> 7;

                if y > 0 && y < HEIGHT as i32 && x > 0 && x < WIDTH as i32 {
                    let o = (x + WIDTH as i32 * y) as usize;
                    let zz = ((x6 - K2) >> 15) as i8;
                    if zz < z[o] {
                        z[o] = zz;
                        let index = if n > 0 { n as usize } else { 0 };
                        buf[o] = shade(index);
                    }
                }

                rotate!(5, 8, c_i, s_i);
            }
            rotate!(9, 7, c_j, s_j);
        }

        write_frame(&mut out, &buf, || {})?;
        out.flush()?;

        rotate!(5, 7, c_a, s_a);
        rotate!(5, 8, c_b, s_b);

        sleep(Duration::from_millis(15));
        write!(out, "\x1b[23A")?;
        out.flush()?;
    }
}
