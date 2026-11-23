pub use crate::prelude::*;

/// Observed launch mode. DIRECT_POOL is a direct launch into an active market; it does not imply a bonding curve, migration time, or graduation. BONDING_CURVE and AUCTION retain their actual lifecycle evidence.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LaunchMode {
    DirectPool,
    BondingCurve,
    Auction,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for LaunchMode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::DirectPool => serializer.serialize_str("DIRECT_POOL"),
            Self::BondingCurve => serializer.serialize_str("BONDING_CURVE"),
            Self::Auction => serializer.serialize_str("AUCTION"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for LaunchMode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "DIRECT_POOL" => Ok(Self::DirectPool),
            "BONDING_CURVE" => Ok(Self::BondingCurve),
            "AUCTION" => Ok(Self::Auction),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for LaunchMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DirectPool => write!(f, "DIRECT_POOL"),
            Self::BondingCurve => write!(f, "BONDING_CURVE"),
            Self::Auction => write!(f, "AUCTION"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
