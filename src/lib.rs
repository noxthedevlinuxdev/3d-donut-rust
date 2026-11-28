//! A spinning terminal donut, with a small v2 CLI.
//!
//! The library owns argument parsing, themes, and both renderers; the
//! binaries are thin entry points.

pub mod cli;
pub mod render;
pub mod theme;

use std::io::{self, BufWriter, Write};

use cli::Outcome;

/// Entry point for the `donut` CLI.
pub fn run() -> io::Result<()> {
    run_inner(false)
}

/// Entry point for the legacy `donut-no-math` binary.
pub fn run_no_math() -> io::Result<()> {
    run_inner(true)
}

fn run_inner(force_no_math: bool) -> io::Result<()> {
    match cli::parse() {
        Outcome::Info(text) => {
            let stdout = io::stdout();
            let mut out = BufWriter::new(stdout.lock());
            write!(out, "{text}")?;
            out.flush()
        }
        Outcome::Error(text) => {
            eprintln!("donut: {text}");
            std::process::exit(2);
        }
        Outcome::Run(mut config) => {
            if force_no_math {
                config.no_math = true;
            }

            let stdout = io::stdout();
            let mut out = BufWriter::new(stdout.lock());

            if config.no_math {
                render::render_fixed(&config, &mut out)
            } else {
                render::render_float(&config, &mut out)
            }
        }
    }
}
