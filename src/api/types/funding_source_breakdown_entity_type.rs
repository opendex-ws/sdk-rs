pub use crate::prelude::*;

/// What kind of entity the source is.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FundingSourceBreakdownEntityType {
    Cex,
    Bridge,
    Dex,
    Service,
    Unknown,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for FundingSourceBreakdownEntityType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Cex => serializer.serialize_str("cex"),
            Self::Bridge => serializer.serialize_str("bridge"),
            Self::Dex => serializer.serialize_str("dex"),
            Self::Service => serializer.serialize_str("service"),
            Self::Unknown => serializer.serialize_str("unknown"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for FundingSourceBreakdownEntityType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "cex" => Ok(Self::Cex),
            "bridge" => Ok(Self::Bridge),
            "dex" => Ok(Self::Dex),
            "service" => Ok(Self::Service),
            "unknown" => Ok(Self::Unknown),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for FundingSourceBreakdownEntityType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cex => write!(f, "cex"),
            Self::Bridge => write!(f, "bridge"),
            Self::Dex => write!(f, "dex"),
            Self::Service => write!(f, "service"),
            Self::Unknown => write!(f, "unknown"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
