pub use crate::prelude::*;

/// Supported ranking time windows are `1d` (1 day), `3d` (3 days), `7d` (7 days), and `30d` (30 days).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WatchlistRankingTimeframe {
    OneD,
    ThreeD,
    SevenD,
    ThirtyD,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WatchlistRankingTimeframe {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::OneD => serializer.serialize_str("1d"),
            Self::ThreeD => serializer.serialize_str("3d"),
            Self::SevenD => serializer.serialize_str("7d"),
            Self::ThirtyD => serializer.serialize_str("30d"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WatchlistRankingTimeframe {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "1d" => Ok(Self::OneD),
            "3d" => Ok(Self::ThreeD),
            "7d" => Ok(Self::SevenD),
            "30d" => Ok(Self::ThirtyD),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WatchlistRankingTimeframe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OneD => write!(f, "1d"),
            Self::ThreeD => write!(f, "3d"),
            Self::SevenD => write!(f, "7d"),
            Self::ThirtyD => write!(f, "30d"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
