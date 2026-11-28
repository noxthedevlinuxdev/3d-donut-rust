/// Number of luminance steps used by every theme.
pub const LEVELS: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub name: &'static str,
    pub description: &'static str,
    pub chars: &'static [u8; LEVELS],
    pub colors: &'static [[u8; 3]; LEVELS],
}

const CLASSIC: Theme = Theme {
    name: "classic",
    description: "warm amber to white (original ramp)",
    chars: b".,-~:;=!*#$@",
    colors: &[
        [64, 52, 40],
        [96, 78, 58],
        [128, 104, 74],
        [160, 130, 90],
        [192, 156, 104],
        [220, 182, 126],
        [240, 206, 152],
        [250, 224, 180],
        [255, 240, 210],
        [255, 248, 228],
        [255, 252, 244],
        [255, 255, 255],
    ],
};

const NEON: Theme = Theme {
    name: "neon",
    description: "cyan through magenta",
    chars: b" .,:;i1tfCG@",
    colors: &[
        [0, 32, 64],
        [0, 64, 96],
        [0, 96, 128],
        [0, 128, 160],
        [0, 160, 192],
        [0, 192, 224],
        [0, 224, 255],
        [64, 192, 255],
        [128, 128, 255],
        [192, 64, 255],
        [255, 0, 224],
        [255, 128, 255],
    ],
};

const SUNSET: Theme = Theme {
    name: "sunset",
    description: "violet, ember, and gold",
    chars: b" .,:;i1tfCG@",
    colors: &[
        [48, 0, 64],
        [80, 0, 96],
        [112, 16, 96],
        [144, 32, 80],
        [176, 48, 64],
        [208, 64, 48],
        [232, 96, 32],
        [248, 128, 32],
        [255, 160, 48],
        [255, 192, 80],
        [255, 224, 128],
        [255, 248, 192],
    ],
};

const MATRIX: Theme = Theme {
    name: "matrix",
    description: "terminal greens",
    chars: b" .,:;i1tfCG@",
    colors: &[
        [0, 24, 0],
        [0, 40, 0],
        [0, 56, 0],
        [0, 80, 8],
        [0, 104, 12],
        [0, 128, 16],
        [0, 152, 20],
        [0, 176, 24],
        [0, 200, 32],
        [32, 224, 48],
        [96, 244, 112],
        [176, 255, 176],
    ],
};

const ICE: Theme = Theme {
    name: "ice",
    description: "cold blue to white",
    chars: b" .,:;i1tfCG@",
    colors: &[
        [16, 32, 64],
        [24, 48, 88],
        [32, 64, 112],
        [40, 80, 136],
        [48, 96, 160],
        [56, 112, 184],
        [72, 136, 200],
        [96, 160, 216],
        [128, 184, 232],
        [160, 208, 244],
        [200, 232, 252],
        [240, 250, 255],
    ],
};

const MONO: Theme = Theme {
    name: "mono",
    description: "clean grayscale",
    chars: b" .,:;i1tfCG@",
    colors: &[
        [24, 24, 24],
        [48, 48, 48],
        [72, 72, 72],
        [96, 96, 96],
        [120, 120, 120],
        [144, 144, 144],
        [168, 168, 168],
        [192, 192, 192],
        [216, 216, 216],
        [236, 236, 236],
        [248, 248, 248],
        [255, 255, 255],
    ],
};

pub const THEMES: &[Theme] = &[CLASSIC, NEON, SUNSET, MATRIX, ICE, MONO];

pub fn find(name: &str) -> Option<Theme> {
    THEMES
        .iter()
        .find(|theme| theme.name.eq_ignore_ascii_case(name))
        .copied()
}

pub fn list() -> String {
    let mut out = String::from("Available themes:\n");
    for theme in THEMES {
        out.push_str(&format!("  {:<8} {}\n", theme.name, theme.description));
    }
    out.push_str("\nExample: donut --theme neon --color\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_is_case_insensitive() {
        assert_eq!(find("NeOn").map(|theme| theme.name), Some("neon"));
    }

    #[test]
    fn every_theme_has_a_ramp_and_palette() {
        for theme in THEMES {
            assert_eq!(theme.chars.len(), LEVELS);
            assert_eq!(theme.colors.len(), LEVELS);
        }
    }

    #[test]
    fn list_contains_every_theme() {
        let listed = list();
        for theme in THEMES {
            assert!(listed.contains(theme.name));
        }
    }
}
