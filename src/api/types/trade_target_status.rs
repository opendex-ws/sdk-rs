pub use crate::prelude::*;

/// `LIVE` while the target can still fire; `MET` once it has.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TradeTargetStatus {
    Live,
    Met,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TradeTargetStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Live => serializer.serialize_str("LIVE"),
            Self::Met => serializer.serialize_str("MET"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TradeTargetStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "LIVE" => Ok(Self::Live),
            "MET" => Ok(Self::Met),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TradeTargetStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Live => write!(f, "LIVE"),
            Self::Met => write!(f, "MET"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
