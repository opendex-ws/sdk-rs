pub use crate::prelude::*;

/// What happened: `ABORT` aborted swaps but kept tracking, `CANCEL` stopped tracking, and `ABORT_ALL` did both.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TradeAbortCancelDetailAction {
    Abort,
    Cancel,
    AbortAll,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TradeAbortCancelDetailAction {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Abort => serializer.serialize_str("ABORT"),
            Self::Cancel => serializer.serialize_str("CANCEL"),
            Self::AbortAll => serializer.serialize_str("ABORT_ALL"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TradeAbortCancelDetailAction {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "ABORT" => Ok(Self::Abort),
            "CANCEL" => Ok(Self::Cancel),
            "ABORT_ALL" => Ok(Self::AbortAll),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TradeAbortCancelDetailAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Abort => write!(f, "ABORT"),
            Self::Cancel => write!(f, "CANCEL"),
            Self::AbortAll => write!(f, "ABORT_ALL"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
