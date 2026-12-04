use std::fmt;

use rmcp::schemars::{self, JsonSchema};
use serde::{Deserialize, Serialize, Serializer};

/// Premiere adresse de la zone RAM : tout ce qui est en dessous est en ROM.
pub const RAM_START: u8 = 0x40;

/// Adresse d'une case de la barrette (0x00 a 0xFF).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Address(pub u8);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Zone {
    Rom,
    Ram,
}

impl Address {
    /// Accepte `0x1F`, `0X1f` ou `1F` (hexadecimal, 1 ou 2 chiffres).
    pub fn parse(raw: &str) -> Option<Self> {
        let digits = raw
            .strip_prefix("0x")
            .or_else(|| raw.strip_prefix("0X"))
            .unwrap_or(raw);
        if digits.is_empty() || digits.len() > 2 {
            return None;
        }
        u8::from_str_radix(digits, 16).ok().map(Self)
    }

    pub fn zone(self) -> Zone {
        if self.0 < RAM_START {
            Zone::Rom
        } else {
            Zone::Ram
        }
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "0x{:02X}", self.0)
    }
}

impl Serialize for Address {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hex_with_or_without_prefix() {
        assert_eq!(Address::parse("0x1F"), Some(Address(0x1F)));
        assert_eq!(Address::parse("0X1f"), Some(Address(0x1F)));
        assert_eq!(Address::parse("ff"), Some(Address(0xFF)));
        assert_eq!(Address::parse("7"), Some(Address(0x07)));
    }

    #[test]
    fn rejects_invalid_input() {
        for raw in ["", "0x", "0x100", "zz", "-1", "0x1F0", " 1F"] {
            assert_eq!(Address::parse(raw), None, "{raw}");
        }
    }

    #[test]
    fn formats_as_two_uppercase_hex_digits() {
        assert_eq!(Address(0x0A).to_string(), "0x0A");
    }

    #[test]
    fn splits_rom_and_ram() {
        assert_eq!(Address(RAM_START - 1).zone(), Zone::Rom);
        assert_eq!(Address(RAM_START).zone(), Zone::Ram);
    }
}
