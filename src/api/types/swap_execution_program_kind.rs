pub use crate::prelude::*;

/// Functional program category.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SwapExecutionProgramKind {
    Interface,
    Aggregator,
    Dex,
    Unknown,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SwapExecutionProgramKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Interface => serializer.serialize_str("INTERFACE"),
            Self::Aggregator => serializer.serialize_str("AGGREGATOR"),
            Self::Dex => serializer.serialize_str("DEX"),
            Self::Unknown => serializer.serialize_str("UNKNOWN"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SwapExecutionProgramKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "INTERFACE" => Ok(Self::Interface),
            "AGGREGATOR" => Ok(Self::Aggregator),
            "DEX" => Ok(Self::Dex),
            "UNKNOWN" => Ok(Self::Unknown),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SwapExecutionProgramKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Interface => write!(f, "INTERFACE"),
            Self::Aggregator => write!(f, "AGGREGATOR"),
            Self::Dex => write!(f, "DEX"),
            Self::Unknown => write!(f, "UNKNOWN"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
