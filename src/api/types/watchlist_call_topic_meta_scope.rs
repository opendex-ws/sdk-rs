pub use crate::prelude::*;

/// Reach of the topic: `all`, `family`, or `source`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WatchlistCallTopicMetaScope {
    All,
    Family,
    Source,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WatchlistCallTopicMetaScope {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::All => serializer.serialize_str("all"),
            Self::Family => serializer.serialize_str("family"),
            Self::Source => serializer.serialize_str("source"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WatchlistCallTopicMetaScope {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "all" => Ok(Self::All),
            "family" => Ok(Self::Family),
            "source" => Ok(Self::Source),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WatchlistCallTopicMetaScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::All => write!(f, "all"),
            Self::Family => write!(f, "family"),
            Self::Source => write!(f, "source"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
