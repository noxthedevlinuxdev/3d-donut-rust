# 3d-donut-rust

A spinning 3D donut rendered in the terminal, written in Rust.

No graphics crates, no GPU, no unsafe code — just math, a character buffer, and a depth buffer.

**Website:** https://noxthedevlinuxdev.github.io/3d-donut-rust/

![Rendered donut](output.gif)

## Quick start

```sh
cargo run --release --bin donut
cargo run --release --bin donut-no-math
```

Use `--release` for a smooth animation. Press `Ctrl-C` to stop. With multiple binaries, plain `cargo run` defaults to `donut`.

---

## Install as a CLI

Prebuilt binaries are published for Linux, macOS, and Windows. Each installer downloads the right archive from the latest GitHub release and places `donut` on your PATH. It also installs `donut-no-math`.

### macOS / Linux

```sh
curl -fsSL https://raw.githubusercontent.com/noxthedevlinuxdev/3d-donut-rust/main/install.sh | sh
```

Then run:

```sh
donut
```

The script installs into `$HOME/.local/bin` by default. Override it with `DONUT_INSTALL_DIR`, or pin a version with `DONUT_VERSION`:

```sh
DONUT_INSTALL_DIR=/usr/local/bin DONUT_VERSION=v0.1.0 sh install.sh
```

### Windows (PowerShell)

```powershell
irm https://raw.githubusercontent.com/noxthedevlinuxdev/3d-donut-rust/main/install.ps1 | iex
```

Then open a new terminal and run:

```powershell
donut
```

The Windows installer defaults to `%LOCALAPPDATA%\donut\bin` and adds it to your user PATH. Override with `DONUT_INSTALL_DIR` and `DONUT_VERSION` the same way.

### Manual downloads

Archives and SHA-256 checksums are on the [Releases page](https://github.com/noxthedevlinuxdev/3d-donut-rust/releases):

| Platform | Archive |
|---|---|
| Linux x86_64 (musl) | `donut-x86_64-unknown-linux-musl.tar.gz` |
| Linux x86_64 (glibc) | `donut-x86_64-unknown-linux-gnu.tar.gz` |
| Linux aarch64 | `donut-aarch64-unknown-linux-gnu.tar.gz` |
| macOS Intel | `donut-x86_64-apple-darwin.tar.gz` |
| macOS Apple Silicon | `donut-aarch64-apple-darwin.tar.gz` |
| Windows x86_64 | `donut-x86_64-pc-windows-msvc.zip` |

---

## Project layout

```text
.
├── Cargo.toml
├── Cargo.lock
├── .gitignore
├── README.md
├── output.gif
├── install.sh                  # macOS/Linux CLI installer
├── install.ps1                 # Windows CLI installer
├── docs
│   └── index.html              # GitHub Pages website
├── .github
│   └── workflows
│       ├── release.yml         # cross-platform release binaries
│       └── pages.yml           # GitHub Pages deployment
└── src
    ├── lib.rs                  # shared terminal-buffer helpers
    ├── main.rs                 # floating-point renderer (`donut`)
    └── bin
        └── donut_no_math.rs    # fixed-point renderer (`donut-no-math`)
```

| Binary | Source | Math |
|---|---|---|
| `donut` | `src/main.rs` | `f32` with `sin`/`cos` |
| `donut-no-math` | `src/bin/donut_no_math.rs` | integer fixed-point, no math library |

---

## The big idea

The program does not use a 3D engine or ray tracing. Every frame it:

1. Samples points on the surface of a torus.
2. Rotates each point in 3D.
3. Projects it into an `80 × 22` grid of terminal characters.
4. Keeps only the nearest point per cell with a z-buffer.
5. Picks a character from a brightness ramp based on surface lighting.
6. Prints the grid, sleeps briefly, advances the rotation angles, and repeats.

A torus is a donut shape defined by two radii:

- major radius `R2 = 2` — distance from the center to the center of the tube
- tube radius `R1 = 1` — thickness of the tube

Two angles sample its surface:

- `j` moves around the big ring
- `i` moves around the tube cross-section

Two more angles animate it:

- `A` tilts the donut around the x-axis
- `B` spins it around the viewing axis

---

## Shared pieces: `src/lib.rs`

### Screen model

```rust
pub const WIDTH: usize = 80;
pub const HEIGHT: usize = 22;
pub const SCREEN: usize = WIDTH * HEIGHT; // 1760
pub const LUMINANCE: &[u8; 12] = b".,-~:;=!*#$@";
```

The screen is a flat buffer of 1760 bytes indexed as:

```text
o = x + 80 * y
```

`LUMINANCE` runs from darkest to brightest:

```text
. , - ~ : ; = ! * # $ @
```

### `shade(index)`

```rust
pub fn shade(index: usize) -> u8 {
    LUMINANCE[index.min(LUMINANCE.len() - 1)]
}
```

Lighting can produce values outside `0..=11`. `shade` clamps them instead of panicking, so a negative result becomes `.` and an overly bright result becomes `@`.

### `write_frame(out, buf, tick)`

```rust
for k in 0..=SCREEN {
    frame.push(if k % WIDTH == 0 { b'\n' } else { buf[k] });
    tick();
}
```

This reproduces the classic print loop:

```text
k % 80 ? buffer[k] : newline
```

At every 80th `k`, a newline is emitted instead of a buffer cell. Because `k` runs from `0` through `1760` inclusive, each frame is 22 lines of **79 characters**. The cells at indices `0`, `80`, `160`, … are skipped.

The `tick` closure runs once per `k`. The floating-point renderer uses it to advance its angles; the integer renderer passes an empty closure.

---

## Floating-point renderer: `src/main.rs`

### State and buffers

```rust
let mut a = 0.0f32;
let mut b = 0.0f32;

loop {
    let mut buf = [b' '; SCREEN];
    let mut z = [0.0f32; SCREEN];
```

- `a` and `b` are the rotation angles.
- `buf` holds the characters for the current frame.
- `z` stores the best depth seen at each cell.

Both buffers are reset every frame.

### Sampling the surface

```rust
let mut j = 0.0f32;
while j < 6.28 {
    let mut i = 0.0f32;
    while i < 6.28 {
        ...
        i += 0.02;
    }
    j += 0.07;
}
```

`6.28 ≈ 2π`. The inner `i` loop is finer because the tube cross-section is small; the outer `j` loop is coarser because the big ring is larger.

### Trig values

```rust
let c = i.sin();
let d = j.cos();
let e = a.sin();
let f = j.sin();
let g = a.cos();
let h = d + 2.0;
let l = i.cos();
let m = b.cos();
let n = b.sin();
let t = c * h * g - f * e;
```

| Variable | Meaning |
|---|---|
| `c` | `sin(i)` |
| `l` | `cos(i)` |
| `d` | `cos(j)` |
| `f` | `sin(j)` |
| `h` | `2 + cos(j)` — distance from the center to the sampled tube point |
| `e`, `g` | `sin(A)`, `cos(A)` |
| `m`, `n` | `cos(B)`, `sin(B)` |

Before rotation, the sampled point is:

```text
x0 = h * l
y0 = h * c
z0 = f
```

### Rotation

`A` rotates around the x-axis:

```text
y1 = y0*cos A - z0*sin A = h*c*g - f*e = t
z1 = y0*sin A + z0*cos A = h*c*e + f*g
x1 = x0                  = h*l
```

`B` then rotates around the viewing axis:

```text
x2 = x1*cos B - y1*sin B = l*h*m - t*n
y2 = x1*sin B + y1*cos B = l*h*n + t*m
```

Those expressions become the screen coordinates.

### Perspective projection

```rust
let inv_z = 1.0 / (c * h * e + f * g + 5.0);
```

The denominator is `z1 + 5`; the camera is 5 units away. `inv_z` is reciprocal depth: larger means closer.

```rust
let x = (40.0 + 30.0 * inv_z * (l * h * m - t * n)) as isize;
let y = (12.0 + 15.0 * inv_z * (l * h * n + t * m)) as isize;
```

- `40` centers horizontally in 80 columns.
- `12` centers vertically in 22 rows.
- `30` is horizontal scale.
- `15` is vertical scale, roughly half because terminal characters are taller than they are wide.
- `as isize` truncates toward zero, like a numeric cast.

### Z-buffer

```rust
if y > 0 && y < HEIGHT as isize && x > 0 && x < WIDTH as isize {
    let o = x as usize + WIDTH * y as usize;
    if inv_z > z[o] {
        z[o] = inv_z;
        ...
        buf[o] = shade(index);
    }
}
```

Bounds are checked before indexing. A later point overwrites an earlier one only when it is closer. This is what hides the back half of the torus.

### Lighting

The unrotated surface normal is roughly:

```text
(d*l, d*c, f)
```

After the two rotations, dotting it with a fixed light direction `(0, -1, -1)` gives:

```text
(f*e - c*d*g)*m - c*d*e - f*g - l*d*n
```

The code scales that by 8:

```rust
let light = 8.0
    * ((f * e - c * d * g) * m - c * d * e - f * g - l * d * n);
let index = if light > 0.0 { light as usize } else { 0 };
buf[o] = shade(index);
```

The light vector is not normalized, so the brightest values can reach about `11`, the last index in the ramp. Negative light becomes `.`.

### Frame loop

```rust
write!(out, "\x1b[H")?;

write_frame(&mut out, &buf, || {
    a += 0.00004;
    b += 0.00002;
})?;
out.flush()?;

sleep(Duration::from_millis(30));
```

- `\x1b[2J` clears the terminal once at startup.
- `\x1b[H` moves the cursor home before each frame.
- The closure advances `A` and `B` once per `k` — 1761 times per frame.
- `flush()` pushes the buffered frame out through `BufWriter`.
- `sleep(30ms)` targets about 33 FPS.

---

## Fixed-point renderer: `src/bin/donut_no_math.rs`

This renderer performs the same geometry with integer arithmetic only.

### Fixed-point representation

`1024` represents `1.0`:

```rust
let mut s_a = 1024i32;
let mut c_a = 0i32;
```

So `sin(A) = 1024`, `cos(A) = 0` starts at `A = 90°`.

Constants:

```rust
const R1: i32 = 1;
const R2: i32 = 2048;        // 2.0 * 1024
const K2: i32 = 5120 * 1024; // 5.0 * 1024 * 1024
```

Extra factors of 1024 preserve precision through the integer divisions.

### The `rotate!` macro

```rust
macro_rules! rotate {
    ($mul:expr, $shift:expr, $x:ident, $y:ident) => {{
        let mul = $mul as i32;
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
```

It has two jobs.

**1. Small-angle rotation**

```text
x' = x - (mul * y) >> shift
y' = y + (mul * x) >> shift
```

For a `(cos, sin)` pair, this rotates by approximately `mul / 2^shift` radians.

**2. Renormalization**

The pair should satisfy `x² + y² ≈ 1024²`. The scale term is:

```text
(3*1024² - x² - y²) >> 11
```

When the vector is exactly unit length, this equals `1024`, so `x * scale >> 10` leaves it unchanged. If the vector drifts longer or shorter, the scale pulls it back.

`wrapping_*` methods emulate fixed-width integer behavior without Rust overflow panics.

### Loop counts

```rust
for _ in 0..90 {
    ...
    for _ in 0..324 {
        ...
        rotate!(5, 8, c_i, s_i);
    }
    rotate!(9, 7, c_j, s_j);
}
```

Instead of floating-point `while` loops, it uses fixed iteration counts:

- 324 inner steps for `i`
- 90 outer steps for `j`

The rotations advance `i` by about `5/256` radians and `j` by about `9/128` radians per step.

### Geometry and projection

```rust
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
```

Right shifts by 10 divide by 1024, scaling fixed-point products back down. `x6` corresponds to `(z + K2)`; the fixed-point factors cancel in the division, leaving screen coordinates in the same range as the floating-point version.

### Depth and lighting

```rust
let zz = ((x6 - K2) >> 15) as i8;
if zz < z[o] {
    z[o] = zz;
    ...
}
```

The depth buffer starts at `127`, and smaller values win because smaller raw depth means nearer. This is the integer analogue of “larger reciprocal depth wins” in the float renderer.

Lighting uses the same dot-product idea, shifted into range:

```rust
let light_sum = (-c_a).wrapping_mul(x7)
    - c_b.wrapping_mul(((-s_a).wrapping_mul(x7) >> 10).wrapping_add(x2))
    - c_i.wrapping_mul(c_j.wrapping_mul(s_b) >> 10);
let n = ((light_sum >> 10).wrapping_sub(x5)) >> 7;
```

### Frame loop

```rust
write_frame(&mut out, &buf, || {})?;
out.flush()?;

rotate!(5, 7, c_a, s_a);
rotate!(5, 8, c_b, s_b);

sleep(Duration::from_millis(15));
write!(out, "\x1b[23A")?;
out.flush()?;
```

- Printing does not advance the angles; `tick` is empty.
- Angles advance after drawing, using `rotate!`.
- It sleeps 15ms instead of 30ms.
- `\x1b[23A` moves the cursor back up over the previous frame instead of homing it.

---

## Why it reads as 3D

Three effects do most of the work:

1. **Perspective** — dividing by `z + 5` makes the front of the torus larger.
2. **Hidden surfaces** — the z-buffer keeps nearer points and discards farther ones.
3. **Shading** — brightness comes from the rotated surface normal, so the curved surface has light and dark sides.

The animation comes from slowly changing `A` and `B`, which rotates the sampled geometry before projection.

---

## Releases and website

Pushing a `v*` tag (for example `v0.1.0`) runs `.github/workflows/release.yml`. It cross-compiles every target in the table above, packages `donut` and `donut-no-math`, generates `checksums.txt`, and publishes a GitHub Release with generated notes.

`.github/workflows/pages.yml` deploys `docs/` to GitHub Pages on every push to `main`, so the website at https://noxthedevlinuxdev.github.io/3d-donut-rust/ stays in sync with the repository.

---

## Rust implementation notes

- No dependencies outside the standard library.
- Index bounds are checked before buffer access.
- The luminance index is clamped instead of risking an out-of-bounds character lookup.
- `write_frame` avoids reading one element past the buffer at `k == 1760`.
- `BufWriter` batches terminal output into fewer writes.
- `?` propagates I/O errors.
- The integer renderer uses `wrapping_*` arithmetic to keep fixed-point overflow well-defined.
