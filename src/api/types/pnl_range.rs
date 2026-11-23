pub use crate::prelude::*;

/// Supported rolling closure ranges. Open positions retain their lifetime P&L.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PnlRange {
    TwentyFourH,
    SevenD,
    ThirtyD,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PnlRange {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::TwentyFourH => serializer.serialize_str("24h"),
            Self::SevenD => serializer.serialize_str("7d"),
            Self::ThirtyD => serializer.serialize_str("30d"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PnlRange {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "24h" => Ok(Self::TwentyFourH),
            "7d" => Ok(Self::SevenD),
            "30d" => Ok(Self::ThirtyD),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PnlRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TwentyFourH => write!(f, "24h"),
            Self::SevenD => write!(f, "7d"),
            Self::ThirtyD => write!(f, "30d"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
