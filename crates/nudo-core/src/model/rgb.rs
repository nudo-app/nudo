//! The color of a label.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// A 24-bit color, `0xRRGGBB`. On the wire and in `--json` it is six lowercase hex digits
/// such as `"d93f0b"`, the form Forgejo and GitHub use for label colors. Parsing also
/// takes a leading `#` and uppercase digits. The palette and the text color that goes on
/// it are in [`crate::color`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Rgb(u32);

impl Rgb {
    pub const BLACK: Self = Self(0x00_0000);
    pub const WHITE: Self = Self(0xff_ffff);

    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self((r as u32) << 16 | (g as u32) << 8 | b as u32)
    }

    /// The color `0xRRGGBB`, or `None` above `0xffffff`.
    pub const fn from_u32(value: u32) -> Option<Self> {
        if value <= 0xff_ffff {
            Some(Self(value))
        } else {
            None
        }
    }

    pub const fn as_u32(self) -> u32 {
        self.0
    }

    /// Red, green and blue, each 0–255.
    pub const fn channels(self) -> [u8; 3] {
        let [_, r, g, b] = self.0.to_be_bytes();
        [r, g, b]
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:06x}", self.0)
    }
}

/// A color that is not `rrggbb` or `#rrggbb` in hex digits.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid color '{0}': expected six hex digits such as d93f0b")]
pub struct InvalidColor(pub String);

impl FromStr for Rgb {
    type Err = InvalidColor;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let hex = s.strip_prefix('#').unwrap_or(s);
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(InvalidColor(s.to_string()));
        }
        u32::from_str_radix(hex, 16)
            .map(Self)
            .map_err(|_| InvalidColor(s.to_string()))
    }
}

impl Serialize for Rgb {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Rgb {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = <std::borrow::Cow<'de, str>>::deserialize(deserializer)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}
