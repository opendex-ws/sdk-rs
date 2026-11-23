pub use crate::prelude::*;

/// `NORMAL` or `TRAILING`. Stop-loss only, and defaults to `NORMAL`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TradeSwapTargetSnapshotMode {
    Normal,
    Trailing,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TradeSwapTargetSnapshotMode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Normal => serializer.serialize_str("NORMAL"),
            Self::Trailing => serializer.serialize_str("TRAILING"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TradeSwapTargetSnapshotMode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "NORMAL" => Ok(Self::Normal),
            "TRAILING" => Ok(Self::Trailing),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TradeSwapTargetSnapshotMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Normal => write!(f, "NORMAL"),
            Self::Trailing => write!(f, "TRAILING"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
