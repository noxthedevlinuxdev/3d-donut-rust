use std::env;
use std::io::{self, IsTerminal};

use crate::theme::{self, Theme};

#[derive(Clone, Debug)]
pub struct Config {
    pub theme: Theme,
    pub color: bool,
    pub invert: bool,
    pub no_math: bool,
    pub fps: Option<u32>,
    pub speed: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: theme::find("classic").unwrap(),
            color: io::stdout().is_terminal(),
            invert: false,
            no_math: false,
            fps: None,
            speed: 1.0,
        }
    }
}

pub enum Outcome {
    Run(Config),
    Info(String),
    Error(String),
}

fn take_value(args: &[String], index: &mut usize, flag: &str) -> Result<String, String> {
    if *index + 1 >= args.len() {
        Err(format!("{flag} requires a value"))
    } else {
        *index += 1;
        Ok(args[*index].clone())
    }
}

pub fn parse() -> Outcome {
    let args: Vec<String> = env::args().skip(1).collect();

    match args.first().map(String::as_str) {
        Some("help" | "-h" | "--help") => return Outcome::Info(help()),
        Some("themes" | "--list-themes") => return Outcome::Info(theme::list()),
        Some("-V" | "--version") => {
            return Outcome::Info(format!("donut {}\n", env!("CARGO_PKG_VERSION")));
        }
        _ => {}
    }

    let mut config = Config::default();
    let mut color_override = None;
    let mut i = 0;

    while i < args.len() {
        let arg = args[i].as_str();

        let result: Result<(), String> = match arg {
            "-t" | "--theme" => match take_value(&args, &mut i, arg) {
                Ok(name) => match theme::find(&name) {
                    Some(found) => {
                        config.theme = found;
                        Ok(())
                    }
                    None => Err(format!(
                        "unknown theme '{name}'. Run `donut --list-themes` to see options"
                    )),
                },
                Err(err) => Err(err),
            },
            "--color" => {
                color_override = Some(true);
                Ok(())
            }
            "--no-color" => {
                color_override = Some(false);
                Ok(())
            }
            "--invert" => {
                config.invert = true;
                Ok(())
            }
            "--no-math" => {
                config.no_math = true;
                Ok(())
            }
            "--math" => {
                config.no_math = false;
                Ok(())
            }
            "-f" | "--fps" => match take_value(&args, &mut i, arg) {
                Ok(raw) => match raw.parse::<u32>() {
                    Ok(fps) if (1..=240).contains(&fps) => {
                        config.fps = Some(fps);
                        Ok(())
                    }
                    _ => Err("fps must be a number between 1 and 240".to_string()),
                },
                Err(err) => Err(err),
            },
            "-s" | "--speed" => match take_value(&args, &mut i, arg) {
                Ok(raw) => match raw.parse::<f32>() {
                    Ok(speed) if speed.is_finite() && (0.0..=10.0).contains(&speed) => {
                        config.speed = speed;
                        Ok(())
                    }
                    _ => Err("speed must be a number between 0 and 10".to_string()),
                },
                Err(err) => Err(err),
            },
            _ => {
                if let Some(name) = arg.strip_prefix("--theme=") {
                    match theme::find(name) {
                        Some(found) => {
                            config.theme = found;
                            Ok(())
                        }
                        None => Err(format!("unknown theme '{name}'")),
                    }
                } else if let Some(raw) = arg.strip_prefix("--fps=") {
                    match raw.parse::<u32>() {
                        Ok(fps) if (1..=240).contains(&fps) => {
                            config.fps = Some(fps);
                            Ok(())
                        }
                        _ => Err("fps must be a number between 1 and 240".to_string()),
                    }
                } else if let Some(raw) = arg.strip_prefix("--speed=") {
                    match raw.parse::<f32>() {
                        Ok(speed) if speed.is_finite() && (0.0..=10.0).contains(&speed) => {
                            config.speed = speed;
                            Ok(())
                        }
                        _ => Err("speed must be a number between 0 and 10".to_string()),
                    }
                } else {
                    Err(format!("unknown option '{arg}'. Try `donut --help`"))
                }
            }
        };

        if let Err(err) = result {
            return Outcome::Error(err);
        }

        i += 1;
    }

    if let Some(color) = color_override {
        config.color = color;
    }

    Outcome::Run(config)
}

pub fn help() -> String {
    let text = r#"donut {version}

A spinning 3D donut for your terminal.

Usage:
  donut [OPTIONS]

Options:
  -t, --theme <NAME>   Color theme: classic, neon, sunset, matrix, ice, mono
      --list-themes     List available themes
      --color           Force ANSI truecolor output
      --no-color        Disable color output
      --invert          Reverse the brightness ramp
  -f, --fps <N>         Frame rate, 1-240 (default: 30, or 60 with --no-math)
  -s, --speed <X>       Rotation speed multiplier, 0-10 (default: 1)
      --no-math         Use the fixed-point renderer
      --math            Use the floating-point renderer
  -h, --help            Show this help
  -V, --version         Show the version

Examples:
  donut --color --theme neon
  donut --theme matrix --no-math --fps 60
  donut --theme sunset --speed 2 --invert
  donut --list-themes
"#;
    text.replace("{version}", env!("CARGO_PKG_VERSION"))
}
