pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SellTargetStatus {
    Live,
    Met,
    Replaced,
    Removed,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SellTargetStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Live => serializer.serialize_str("LIVE"),
            Self::Met => serializer.serialize_str("MET"),
            Self::Replaced => serializer.serialize_str("REPLACED"),
            Self::Removed => serializer.serialize_str("REMOVED"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SellTargetStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "LIVE" => Ok(Self::Live),
            "MET" => Ok(Self::Met),
            "REPLACED" => Ok(Self::Replaced),
            "REMOVED" => Ok(Self::Removed),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SellTargetStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Live => write!(f, "LIVE"),
            Self::Met => write!(f, "MET"),
            Self::Replaced => write!(f, "REPLACED"),
            Self::Removed => write!(f, "REMOVED"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
