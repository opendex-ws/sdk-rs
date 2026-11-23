pub use crate::prelude::*;

/// Position filter.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PolymarketPositionStatus {
    Open,
    Closed,
    Redeemable,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PolymarketPositionStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Open => serializer.serialize_str("OPEN"),
            Self::Closed => serializer.serialize_str("CLOSED"),
            Self::Redeemable => serializer.serialize_str("REDEEMABLE"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PolymarketPositionStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "OPEN" => Ok(Self::Open),
            "CLOSED" => Ok(Self::Closed),
            "REDEEMABLE" => Ok(Self::Redeemable),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PolymarketPositionStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open => write!(f, "OPEN"),
            Self::Closed => write!(f, "CLOSED"),
            Self::Redeemable => write!(f, "REDEEMABLE"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
