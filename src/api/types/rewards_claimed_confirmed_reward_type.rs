pub use crate::prelude::*;

/// Type of reward being claimed: `AFFILIATE` or `CASHBACK`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RewardsClaimedConfirmedRewardType {
    Affiliate,
    Cashback,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for RewardsClaimedConfirmedRewardType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Affiliate => serializer.serialize_str("AFFILIATE"),
            Self::Cashback => serializer.serialize_str("CASHBACK"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for RewardsClaimedConfirmedRewardType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "AFFILIATE" => Ok(Self::Affiliate),
            "CASHBACK" => Ok(Self::Cashback),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for RewardsClaimedConfirmedRewardType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Affiliate => write!(f, "AFFILIATE"),
            Self::Cashback => write!(f, "CASHBACK"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
