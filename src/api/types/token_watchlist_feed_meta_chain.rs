pub use crate::prelude::*;

/// Chain for the token-scoped watchlist feed. Use it with `address` to identify the feed's token.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TokenWatchlistFeedMetaChain {
    Sol,
    Rh,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TokenWatchlistFeedMetaChain {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Sol => serializer.serialize_str("SOL"),
            Self::Rh => serializer.serialize_str("RH"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TokenWatchlistFeedMetaChain {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "SOL" => Ok(Self::Sol),
            "RH" => Ok(Self::Rh),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TokenWatchlistFeedMetaChain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sol => write!(f, "SOL"),
            Self::Rh => write!(f, "RH"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
