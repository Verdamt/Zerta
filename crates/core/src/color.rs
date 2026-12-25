use crate::error::CoreError;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// 8-bit sRGB color triplet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    /// Constructs a new `Rgb` color.
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Converts to `Rgba` with full opacity (`255`).
    #[must_use]
    pub const fn with_alpha(self, a: u8) -> Rgba {
        Rgba {
            r: self.r,
            g: self.g,
            b: self.b,
            a,
        }
    }

    /// Formats as lowercase `#rrggbb`.
    #[must_use]
    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// Parses `#rgb`, `#rrggbb`, or `rgb(r, g, b)`.
    pub fn parse(input: &str) -> Result<Self, CoreError> {
        let rgba = Rgba::parse(input)?;
        Ok(rgba.to_rgb())
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

/// 8-bit sRGBA color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    /// Constructs a new `Rgba` color.
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Drops the alpha channel.
    #[must_use]
    pub const fn to_rgb(self) -> Rgb {
        Rgb {
            r: self.r,
            g: self.g,
            b: self.b,
        }
    }

    /// Parses `#rgb`, `#rrggbb`, `#rrggbbaa`, `rgb(r,g,b)`, `rgba(r,g,b,a)`,
    /// or basic CSS named colors (`red`, `yellow`, `black`, `white`).
    pub fn parse(input: &str) -> Result<Self, CoreError> {
        let s = input.trim();
        if let Some(hex) = s.strip_prefix('#') {
            return parse_hex(hex, input);
        }
        let lower = s.to_ascii_lowercase();
        if let Some(inner) = lower.strip_prefix("rgb(").and_then(|v| v.strip_suffix(')')) {
            let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
            if parts.len() != 3 {
                return Err(CoreError::InvalidColor {
                    input: input.to_owned(),
                    reason: "rgb() expects exactly 3 components",
                });
            }
            let r = parse_u8_channel(parts[0], input)?;
            let g = parse_u8_channel(parts[1], input)?;
            let b = parse_u8_channel(parts[2], input)?;
            return Ok(Self::new(r, g, b, 255));
        }
        if let Some(inner) = lower
            .strip_prefix("rgba(")
            .and_then(|v| v.strip_suffix(')'))
        {
            let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
            if parts.len() != 4 {
                return Err(CoreError::InvalidColor {
                    input: input.to_owned(),
                    reason: "rgba() expects exactly 4 components",
                });
            }
            let r = parse_u8_channel(parts[0], input)?;
            let g = parse_u8_channel(parts[1], input)?;
            let b = parse_u8_channel(parts[2], input)?;
            let a_f: f64 = parts[3].parse().map_err(|_| CoreError::InvalidColor {
                input: input.to_owned(),
                reason: "invalid alpha float",
            })?;
            if !a_f.is_finite() || !(0.0..=1.0).contains(&a_f) {
                return Err(CoreError::InvalidColor {
                    input: input.to_owned(),
                    reason: "alpha must be between 0.0 and 1.0",
                });
            }
            return Ok(Self::new(r, g, b, clamp_u8(a_f * 255.0)));
        }
        match lower.as_str() {
            "black" => Ok(Self::new(0, 0, 0, 255)),
            "white" => Ok(Self::new(255, 255, 255, 255)),
            "red" => Ok(Self::new(255, 0, 0, 255)),
            "yellow" => Ok(Self::new(255, 255, 0, 255)),
            "green" => Ok(Self::new(0, 128, 0, 255)),
            "blue" => Ok(Self::new(0, 0, 255, 255)),
            "cyan" => Ok(Self::new(0, 255, 255, 255)),
            "magenta" => Ok(Self::new(255, 0, 255, 255)),
            "transparent" => Ok(Self::new(0, 0, 0, 0)),
            _ => Err(CoreError::InvalidColor {
                input: input.to_owned(),
                reason: "unrecognized color format",
            }),
        }
    }
}

fn parse_hex(hex: &str, original: &str) -> Result<Rgba, CoreError> {
    match hex.len() {
        3 => {
            let r = parse_hex_nibble(&hex[0..1], original)?;
            let g = parse_hex_nibble(&hex[1..2], original)?;
            let b = parse_hex_nibble(&hex[2..3], original)?;
            Ok(Rgba::new(r * 17, g * 17, b * 17, 255))
        }
        6 => {
            let r = parse_hex_byte(&hex[0..2], original)?;
            let g = parse_hex_byte(&hex[2..4], original)?;
            let b = parse_hex_byte(&hex[4..6], original)?;
            Ok(Rgba::new(r, g, b, 255))
        }
        8 => {
            let r = parse_hex_byte(&hex[0..2], original)?;
            let g = parse_hex_byte(&hex[2..4], original)?;
            let b = parse_hex_byte(&hex[4..6], original)?;
            let a = parse_hex_byte(&hex[6..8], original)?;
            Ok(Rgba::new(r, g, b, a))
        }
        _ => Err(CoreError::InvalidColor {
            input: original.to_owned(),
            reason: "hex color must have 3, 6, or 8 hex digits",
        }),
    }
}

fn parse_hex_nibble(s: &str, original: &str) -> Result<u8, CoreError> {
    u8::from_str_radix(s, 16).map_err(|_| CoreError::InvalidColor {
        input: original.to_owned(),
        reason: "invalid hex digit",
    })
}

fn parse_hex_byte(s: &str, original: &str) -> Result<u8, CoreError> {
    u8::from_str_radix(s, 16).map_err(|_| CoreError::InvalidColor {
        input: original.to_owned(),
        reason: "invalid hex byte",
    })
}

fn parse_u8_channel(s: &str, original: &str) -> Result<u8, CoreError> {
    s.parse::<u8>().map_err(|_| CoreError::InvalidColor {
        input: original.to_owned(),
        reason: "channel must be an integer in 0..=255",
    })
}

/// Color transformation operations matching eDEX-UI's `color@3.2.1` terminal `colorFilter` pipeline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorFilterOp {
    Negate,
    Grayscale,
    Lighten(f64),
    Darken(f64),
    Saturate(f64),
    Desaturate(f64),
    Whiten(f64),
    Blacken(f64),
    Fade(f64),
    Opaquer(f64),
    Rotate(f64),
    Mix(f64),
}

impl FromStr for ColorFilterOp {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();
        let Some(open) = trimmed.find('(') else {
            return Err(CoreError::InvalidColorFilter(s.to_owned()));
        };
        if !trimmed.ends_with(')') {
            return Err(CoreError::InvalidColorFilter(s.to_owned()));
        }
        let func = trimmed[..open].trim();
        let arg_str = trimmed[open + 1..trimmed.len() - 1].trim();

        match func {
            "negate" if arg_str.is_empty() => Ok(Self::Negate),
            "grayscale" if arg_str.is_empty() => Ok(Self::Grayscale),
            "lighten" => Ok(Self::Lighten(parse_filter_arg(arg_str, s)?)),
            "darken" => Ok(Self::Darken(parse_filter_arg(arg_str, s)?)),
            "saturate" => Ok(Self::Saturate(parse_filter_arg(arg_str, s)?)),
            "desaturate" => Ok(Self::Desaturate(parse_filter_arg(arg_str, s)?)),
            "whiten" => Ok(Self::Whiten(parse_filter_arg(arg_str, s)?)),
            "blacken" => Ok(Self::Blacken(parse_filter_arg(arg_str, s)?)),
            "fade" => Ok(Self::Fade(parse_filter_arg(arg_str, s)?)),
            "opaquer" => Ok(Self::Opaquer(parse_filter_arg(arg_str, s)?)),
            "rotate" => Ok(Self::Rotate(parse_filter_arg(arg_str, s)?)),
            "mix" => Ok(Self::Mix(parse_filter_arg(arg_str, s)?)),
            _ => Err(CoreError::InvalidColorFilter(s.to_owned())),
        }
    }
}

fn parse_filter_arg(arg: &str, original: &str) -> Result<f64, CoreError> {
    let val: f64 = arg
        .parse()
        .map_err(|_| CoreError::InvalidColorFilter(original.to_owned()))?;
    if !val.is_finite() {
        return Err(CoreError::InvalidColorFilter(original.to_owned()));
    }
    Ok(val)
}

#[derive(Debug, Clone, Copy)]
struct FloatColor {
    r: f64, // 0..=255
    g: f64, // 0..=255
    b: f64, // 0..=255
    a: f64, // 0..=1
}

impl FloatColor {
    fn from_rgb(c: Rgb) -> Self {
        Self {
            r: f64::from(c.r),
            g: f64::from(c.g),
            b: f64::from(c.b),
            a: 1.0,
        }
    }

    fn to_rgb(self) -> Rgb {
        Rgb::new(clamp_u8(self.r), clamp_u8(self.g), clamp_u8(self.b))
    }

    fn negate(self) -> Self {
        Self {
            r: 255.0 - self.r,
            g: 255.0 - self.g,
            b: 255.0 - self.b,
            a: self.a,
        }
    }

    /// Matches `color@3.2.1` Rec. 601 grayscale formula.
    fn grayscale(self) -> Self {
        let val = self.r * 0.299 + self.g * 0.587 + self.b * 0.114;
        Self {
            r: val,
            g: val,
            b: val,
            a: self.a,
        }
    }

    /// Matches `color@3.2.1` Sass-style `mix(other, weight)` where `weight` is the proportion of `other`.
    fn mix(self, other: Self, weight: f64) -> Self {
        let p = weight.clamp(0.0, 1.0);
        let w = 2.0 * p - 1.0;
        let a_diff = other.a - self.a;
        let w1 = if w * a_diff == -1.0 {
            w
        } else {
            (w + a_diff) / (1.0 + w * a_diff)
        };
        let w1 = (w1 + 1.0) / 2.0;
        let w2 = 1.0 - w1;
        Self {
            r: w1 * other.r + w2 * self.r,
            g: w1 * other.g + w2 * self.g,
            b: w1 * other.b + w2 * self.b,
            a: other.a * p + self.a * (1.0 - p),
        }
    }

    fn to_hsl(self) -> (f64, f64, f64) {
        let r = (self.r / 255.0).clamp(0.0, 1.0);
        let g = (self.g / 255.0).clamp(0.0, 1.0);
        let b = (self.b / 255.0).clamp(0.0, 1.0);
        let min = r.min(g).min(b);
        let max = r.max(g).max(b);
        let delta = max - min;

        let mut h = if delta == 0.0 {
            0.0
        } else if (max - r).abs() < f64::EPSILON {
            (g - b) / delta
        } else if (max - g).abs() < f64::EPSILON {
            2.0 + (b - r) / delta
        } else {
            4.0 + (r - g) / delta
        };
        h = (h * 60.0).min(360.0);
        if h < 0.0 {
            h += 360.0;
        }

        let l = (min + max) / 2.0;
        let s = if delta == 0.0 {
            0.0
        } else if l <= 0.5 {
            delta / (max + min)
        } else {
            delta / (2.0 - max - min)
        };
        (h, s * 100.0, l * 100.0)
    }

    fn from_hsl(h: f64, s_pct: f64, l_pct: f64, a: f64) -> Self {
        let h_norm = h.rem_euclid(360.0) / 360.0;
        let s = (s_pct / 100.0).clamp(0.0, 1.0);
        let l = (l_pct / 100.0).clamp(0.0, 1.0);

        if s == 0.0 {
            let v = l * 255.0;
            return Self {
                r: v,
                g: v,
                b: v,
                a,
            };
        }

        let t2 = if l < 0.5 {
            l * (1.0 + s)
        } else {
            l + s - l * s
        };
        let t1 = 2.0 * l - t2;

        let channel = |offset: f64| -> f64 {
            let mut t3 = h_norm + offset;
            if t3 < 0.0 {
                t3 += 1.0;
            }
            if t3 > 1.0 {
                t3 -= 1.0;
            }
            let v = if 6.0 * t3 < 1.0 {
                t1 + (t2 - t1) * 6.0 * t3
            } else if 2.0 * t3 < 1.0 {
                t2
            } else if 3.0 * t3 < 2.0 {
                t1 + (t2 - t1) * (2.0 / 3.0 - t3) * 6.0
            } else {
                t1
            };
            v * 255.0
        };

        Self {
            r: channel(1.0 / 3.0),
            g: channel(0.0),
            b: channel(-1.0 / 3.0),
            a,
        }
    }

    fn to_hwb(self) -> (f64, f64, f64) {
        let (h, _, _) = self.to_hsl();
        let r = (self.r / 255.0).clamp(0.0, 1.0);
        let g = (self.g / 255.0).clamp(0.0, 1.0);
        let b = (self.b / 255.0).clamp(0.0, 1.0);
        let w = r.min(g).min(b) * 100.0;
        let bl = (1.0 - r.max(g).max(b)) * 100.0;
        (h, w, bl)
    }

    fn from_hwb(h: f64, w_pct: f64, b_pct: f64, a: f64) -> Self {
        let mut w = (w_pct / 100.0).clamp(0.0, 1.0);
        let mut bl = (b_pct / 100.0).clamp(0.0, 1.0);
        if w + bl >= 1.0 {
            let gray = (w / (w + bl)) * 255.0;
            return Self {
                r: gray,
                g: gray,
                b: gray,
                a,
            };
        }
        let pure = Self::from_hsl(h, 100.0, 50.0, a);
        let scale = 1.0 - w - bl;
        w *= 255.0;
        bl *= 0.0; // kept for clarity: black reduces scale
        let _ = bl;
        Self {
            r: (pure.r * scale + w).clamp(0.0, 255.0),
            g: (pure.g * scale + w).clamp(0.0, 255.0),
            b: (pure.b * scale + w).clamp(0.0, 255.0),
            a,
        }
    }

    fn apply(self, op: &ColorFilterOp, target: Self) -> Self {
        match *op {
            ColorFilterOp::Negate => self.negate(),
            ColorFilterOp::Grayscale => self.grayscale(),
            ColorFilterOp::Lighten(ratio) => {
                let (h, s, l) = self.to_hsl();
                Self::from_hsl(h, s, (l + l * ratio).clamp(0.0, 100.0), self.a)
            }
            ColorFilterOp::Darken(ratio) => {
                let (h, s, l) = self.to_hsl();
                Self::from_hsl(h, s, (l - l * ratio).clamp(0.0, 100.0), self.a)
            }
            ColorFilterOp::Saturate(ratio) => {
                let (h, s, l) = self.to_hsl();
                Self::from_hsl(h, (s + s * ratio).clamp(0.0, 100.0), l, self.a)
            }
            ColorFilterOp::Desaturate(ratio) => {
                let (h, s, l) = self.to_hsl();
                Self::from_hsl(h, (s - s * ratio).clamp(0.0, 100.0), l, self.a)
            }
            ColorFilterOp::Whiten(ratio) => {
                let (h, w, b) = self.to_hwb();
                Self::from_hwb(h, (w + w * ratio).clamp(0.0, 100.0), b, self.a)
            }
            ColorFilterOp::Blacken(ratio) => {
                let (h, w, b) = self.to_hwb();
                Self::from_hwb(h, w, (b + b * ratio).clamp(0.0, 100.0), self.a)
            }
            ColorFilterOp::Fade(ratio) => Self {
                a: (self.a - self.a * ratio).clamp(0.0, 1.0),
                ..self
            },
            ColorFilterOp::Opaquer(ratio) => Self {
                a: (self.a + self.a * ratio).clamp(0.0, 1.0),
                ..self
            },
            ColorFilterOp::Rotate(deg) => {
                let (h, s, l) = self.to_hsl();
                Self::from_hsl((h + deg).rem_euclid(360.0), s, l, self.a)
            }
            ColorFilterOp::Mix(weight) => self.mix(target, weight),
        }
    }
}

fn clamp_u8(v: f64) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

/// Applies eDEX-UI's terminal ANSI colorization pipeline.
///
/// When `custom_filter` is `None` or empty, applies the default filter:
/// `base.grayscale().mix(theme_accent, 0.3)`.
#[must_use]
pub fn colorify(base: Rgb, theme_accent: Rgb, custom_filter: Option<&[ColorFilterOp]>) -> Rgb {
    let mut color = FloatColor::from_rgb(base);
    let target = FloatColor::from_rgb(theme_accent);

    match custom_filter {
        Some(ops) if !ops.is_empty() => {
            for op in ops {
                color = color.apply(op, target);
            }
        }
        _ => {
            color = color.grayscale().mix(target, 0.3);
        }
    }
    color.to_rgb()
}

/// Canonical Tango base ANSI 16 colors used as inputs to `colorify` in eDEX-UI (`terminal.class.js`).
pub const TANGO_BASE_ANSI: [Rgb; 16] = [
    Rgb::new(0x2e, 0x34, 0x36), // 0  black
    Rgb::new(0xcc, 0x00, 0x00), // 1  red
    Rgb::new(0x4e, 0x9a, 0x06), // 2  green
    Rgb::new(0xc4, 0xa0, 0x00), // 3  yellow
    Rgb::new(0x34, 0x65, 0xa4), // 4  blue
    Rgb::new(0x75, 0x50, 0x7b), // 5  magenta
    Rgb::new(0x06, 0x98, 0x9a), // 6  cyan
    Rgb::new(0xd3, 0xd7, 0xcf), // 7  white
    Rgb::new(0x55, 0x57, 0x53), // 8  bright black
    Rgb::new(0xef, 0x29, 0x29), // 9  bright red
    Rgb::new(0x8a, 0xe2, 0x34), // 10 bright green
    Rgb::new(0xfc, 0xe9, 0x4f), // 11 bright yellow
    Rgb::new(0x72, 0x9f, 0xcf), // 12 bright blue
    Rgb::new(0xad, 0x7f, 0xa8), // 13 bright magenta
    Rgb::new(0x34, 0xe2, 0xe2), // 14 bright cyan
    Rgb::new(0xee, 0xee, 0xec), // 15 bright white
];

/// Fully resolved 16-color terminal ANSI palette.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnsiPalette {
    pub colors: [Rgb; 16],
}

impl AnsiPalette {
    /// Generates a palette by applying `colorify` to `TANGO_BASE_ANSI`,
    /// preferring explicit theme overrides wherever provided.
    #[must_use]
    pub fn resolve(
        theme_accent: Rgb,
        overrides: &[Option<Rgb>; 16],
        custom_filter: Option<&[ColorFilterOp]>,
    ) -> Self {
        let mut colors = [Rgb::new(0, 0, 0); 16];
        for (i, slot) in colors.iter_mut().enumerate() {
            *slot = match overrides[i] {
                Some(explicit) => explicit,
                None => colorify(TANGO_BASE_ANSI[i], theme_accent, custom_filter),
            };
        }
        Self { colors }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn parses_hex_and_rgb_variants() {
        assert_eq!(Rgb::parse("#aacfd1").unwrap(), Rgb::new(170, 207, 209));
        assert_eq!(Rgb::parse("#fff").unwrap(), Rgb::new(255, 255, 255));
        assert_eq!(
            Rgba::parse("rgba(170, 207, 209, 0.3)").unwrap(),
            Rgba::new(170, 207, 209, 77)
        );
        assert_eq!(Rgba::parse("red").unwrap(), Rgba::new(255, 0, 0, 255));
        assert!(Rgba::parse("#12345").is_err());
        assert!(Rgba::parse("rgba(0,0,0,1.5)").is_err());
    }

    #[test]
    fn default_colorify_matches_grayscale_mix_30_percent() {
        let accent = Rgb::new(170, 207, 209);
        let red = Rgb::new(0xcc, 0x00, 0x00); // Rec.601 gray = 204 * 0.299 = 60.996
        let result = colorify(red, accent, None);
        // 0.3 * 170 + 0.7 * 60.996 = 93.7 -> 94
        // 0.3 * 207 + 0.7 * 60.996 = 104.8 -> 105
        // 0.3 * 209 + 0.7 * 60.996 = 105.4 -> 105
        assert_eq!(result, Rgb::new(94, 105, 105));
    }

    #[test]
    fn parses_and_applies_colorfilter_chain() {
        let ops: Vec<ColorFilterOp> = ["rotate(180)", "saturate(0.5)", "mix(0.7)"]
            .iter()
            .map(|s| s.parse().unwrap())
            .collect();
        let accent = Rgb::new(170, 207, 209);
        let out = colorify(Rgb::new(0xcc, 0x00, 0x00), accent, Some(&ops));
        // Red rotated 180 deg becomes cyan (#00cccc), saturated stays cyan, mixed 70% toward accent
        // r: 0.7 * 170 + 0.3 * 0 = 119
        // g: 0.7 * 207 + 0.3 * 204 = 206.1 -> 206
        // b: 0.7 * 209 + 0.3 * 204 = 207.5 -> 208
        assert_eq!(out, Rgb::new(119, 206, 208));
    }

    #[test]
    fn rejects_invalid_color_filters() {
        assert!("eval(1)".parse::<ColorFilterOp>().is_err());
        assert!("rotate(NaN)".parse::<ColorFilterOp>().is_err());
        assert!("grayscale(1)".parse::<ColorFilterOp>().is_err());
        assert!("mix(0.5".parse::<ColorFilterOp>().is_err());
    }

    #[test]
    fn supports_all_twelve_color_filter_operations() {
        let base = Rgb::new(100, 150, 200);
        let accent = Rgb::new(170, 207, 209);
        assert_eq!(
            colorify(base, accent, Some(&[ColorFilterOp::Negate])),
            Rgb::new(155, 105, 55)
        );
        let ops: Vec<ColorFilterOp> = [
            "negate()",
            "grayscale()",
            "lighten(0.1)",
            "darken(0.1)",
            "saturate(0.2)",
            "desaturate(0.2)",
            "whiten(0.1)",
            "blacken(0.1)",
            "fade(0.2)",
            "opaquer(0.2)",
            "rotate(90)",
            "mix(0.5)",
        ]
        .iter()
        .map(|s| s.parse().unwrap())
        .collect();
        let out = colorify(base, accent, Some(&ops));
        assert_ne!(out, base);
    }
}
