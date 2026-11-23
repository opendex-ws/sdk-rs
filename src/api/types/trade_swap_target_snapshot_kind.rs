pub use crate::prelude::*;

/// `TAKE_PROFIT` triggers when the price rises; `STOP_LOSS` when it falls.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TradeSwapTargetSnapshotKind {
    TakeProfit,
    StopLoss,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TradeSwapTargetSnapshotKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::TakeProfit => serializer.serialize_str("TAKE_PROFIT"),
            Self::StopLoss => serializer.serialize_str("STOP_LOSS"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TradeSwapTargetSnapshotKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "TAKE_PROFIT" => Ok(Self::TakeProfit),
            "STOP_LOSS" => Ok(Self::StopLoss),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TradeSwapTargetSnapshotKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TakeProfit => write!(f, "TAKE_PROFIT"),
            Self::StopLoss => write!(f, "STOP_LOSS"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
