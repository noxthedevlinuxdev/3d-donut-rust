//! Shared terminal-frame helpers for the two donut renderers.

use std::io::{self, Write};

pub const WIDTH: usize = 80;
pub const HEIGHT: usize = 22;
pub const SCREEN: usize = WIDTH * HEIGHT;
pub const LUMINANCE: &[u8; 12] = b".,-~:;=!*#$@";

/// Pick a shading character, clamping out-of-range values like the C
/// `".,-~:;=!*#$@"[N > 0 ? N : 0]` lookup but without the undefined behaviour.
pub fn shade(index: usize) -> u8 {
    LUMINANCE[index.min(LUMINANCE.len() - 1)]
}

/// Write one frame using the original `k % 80 ? b[k] : 10` layout.
///
/// `tick` runs once per `k`, which is where the C source advances its angles.
pub fn write_frame<W, F>(out: &mut W, buf: &[u8; SCREEN], mut tick: F) -> io::Result<()>
where
    W: Write,
    F: FnMut(),
{
    let mut frame = Vec::with_capacity(SCREEN + HEIGHT + 1);
    for k in 0..=SCREEN {
        frame.push(if k % WIDTH == 0 { b'\n' } else { buf[k] });
        tick();
    }
    out.write_all(&frame)
}
