# 3d-donut-rust

Rust ports of the classic spinning terminal donut, alongside the original C sources.

![Rendered donut](output.gif)

### "Donut math: how donut.c works" by *Andy Sloane*
https://www.a1k0n.net/2011/07/20/donut-math.html

## Rust ports

Two Rust binaries mirror the C versions:

- `donut` — `f32` plus `sin`/`cos`, matching `Donut.c`
- `donut-no-math` — fixed-point integer math, matching `Donut.c without a math library.c`

Run either with:

```sh
cargo run --release --bin donut
cargo run --release --bin donut-no-math
```
