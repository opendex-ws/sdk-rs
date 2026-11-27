pub use crate::prelude::*;

/// What to download.
/// 
/// `swaps` is raw swaps. `1s` and `5s` are one-second and five-second candles.
/// 15-second candles and coarser stay on the candles route.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum HistoryKind {
    Swaps,
    OneS,
    FiveS,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for HistoryKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Swaps => serializer.serialize_str("swaps"),
            Self::OneS => serializer.serialize_str("1s"),
            Self::FiveS => serializer.serialize_str("5s"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for HistoryKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "swaps" => Ok(Self::Swaps),
            "1s" => Ok(Self::OneS),
            "5s" => Ok(Self::FiveS),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for HistoryKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Swaps => write!(f, "swaps"),
            Self::OneS => write!(f, "1s"),
            Self::FiveS => write!(f, "5s"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
