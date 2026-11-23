pub use crate::prelude::*;

/// Observed V4 pool hook presence. NONE requires evidence of no hook; PRESENT records a hook; UNKNOWN means presence is not established. This field is separate from the token transfer hook.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PoolHookPresence {
    Unknown,
    None,
    Present,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PoolHookPresence {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Unknown => serializer.serialize_str("UNKNOWN"),
            Self::None => serializer.serialize_str("NONE"),
            Self::Present => serializer.serialize_str("PRESENT"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PoolHookPresence {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "UNKNOWN" => Ok(Self::Unknown),
            "NONE" => Ok(Self::None),
            "PRESENT" => Ok(Self::Present),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PoolHookPresence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown => write!(f, "UNKNOWN"),
            Self::None => write!(f, "NONE"),
            Self::Present => write!(f, "PRESENT"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
