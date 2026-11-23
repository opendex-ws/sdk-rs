pub use crate::prelude::*;

/// Pool component review state. UNKNOWN includes absent, stale, or invalidated review. REVIEWED applies only to the recorded code and configuration. UNSAFE records an adverse review. Review state does not establish execution capability.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PoolReviewState {
    Unknown,
    Reviewed,
    Unsafe,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PoolReviewState {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Unknown => serializer.serialize_str("UNKNOWN"),
            Self::Reviewed => serializer.serialize_str("REVIEWED"),
            Self::Unsafe => serializer.serialize_str("UNSAFE"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PoolReviewState {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "UNKNOWN" => Ok(Self::Unknown),
            "REVIEWED" => Ok(Self::Reviewed),
            "UNSAFE" => Ok(Self::Unsafe),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PoolReviewState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown => write!(f, "UNKNOWN"),
            Self::Reviewed => write!(f, "REVIEWED"),
            Self::Unsafe => write!(f, "UNSAFE"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
