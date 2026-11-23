pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PoolReviewReason {
    Unassessed,
    IdentityUnverified,
    IdentityChanged,
    IdentityStale,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PoolReviewReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Unassessed => serializer.serialize_str("UNASSESSED"),
            Self::IdentityUnverified => serializer.serialize_str("IDENTITY_UNVERIFIED"),
            Self::IdentityChanged => serializer.serialize_str("IDENTITY_CHANGED"),
            Self::IdentityStale => serializer.serialize_str("IDENTITY_STALE"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PoolReviewReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "UNASSESSED" => Ok(Self::Unassessed),
            "IDENTITY_UNVERIFIED" => Ok(Self::IdentityUnverified),
            "IDENTITY_CHANGED" => Ok(Self::IdentityChanged),
            "IDENTITY_STALE" => Ok(Self::IdentityStale),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PoolReviewReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unassessed => write!(f, "UNASSESSED"),
            Self::IdentityUnverified => write!(f, "IDENTITY_UNVERIFIED"),
            Self::IdentityChanged => write!(f, "IDENTITY_CHANGED"),
            Self::IdentityStale => write!(f, "IDENTITY_STALE"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
