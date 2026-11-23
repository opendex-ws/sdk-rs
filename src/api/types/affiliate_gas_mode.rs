pub use crate::prelude::*;

/// How the network fee of an EVM chain claim is paid.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AffiliateGasMode {
    Native,
    StableSponsored,
    Insufficient,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for AffiliateGasMode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Native => serializer.serialize_str("native"),
            Self::StableSponsored => serializer.serialize_str("stable_sponsored"),
            Self::Insufficient => serializer.serialize_str("insufficient"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for AffiliateGasMode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "native" => Ok(Self::Native),
            "stable_sponsored" => Ok(Self::StableSponsored),
            "insufficient" => Ok(Self::Insufficient),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for AffiliateGasMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Native => write!(f, "native"),
            Self::StableSponsored => write!(f, "stable_sponsored"),
            Self::Insufficient => write!(f, "insufficient"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
