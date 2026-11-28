# 3d-donut-rust

A spinning 3D donut rendered in the terminal, written in Rust.

![Rendered donut](output.gif)

## Binaries

- `donut` — floating-point version using `f32` and `sin`/`cos`
- `donut-no-math` — fixed-point integer version with no math library

Run either with:

```sh
cargo run --release --bin donut
cargo run --release --bin donut-no-math
```
