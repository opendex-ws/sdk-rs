pub use crate::prelude::*;

/// Whether ordered price history covers the stop-out cohort. This is distinct
/// from result freshness. Unknown tracker coverage is treated as incomplete.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MarketplaceStopOutCoverage {
    Pending,
    Incomplete,
    Complete,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for MarketplaceStopOutCoverage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Pending => serializer.serialize_str("PENDING"),
            Self::Incomplete => serializer.serialize_str("INCOMPLETE"),
            Self::Complete => serializer.serialize_str("COMPLETE"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for MarketplaceStopOutCoverage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "PENDING" => Ok(Self::Pending),
            "INCOMPLETE" => Ok(Self::Incomplete),
            "COMPLETE" => Ok(Self::Complete),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for MarketplaceStopOutCoverage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pending => write!(f, "PENDING"),
            Self::Incomplete => write!(f, "INCOMPLETE"),
            Self::Complete => write!(f, "COMPLETE"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
