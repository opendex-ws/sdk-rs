pub use crate::prelude::*;

/// Scanner view the window uses. Omitted when the window has none.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ScannerWsMetaView {
    New,
    Trending,
    TopVolume,
    TopGainers,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ScannerWsMetaView {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::New => serializer.serialize_str("new"),
            Self::Trending => serializer.serialize_str("trending"),
            Self::TopVolume => serializer.serialize_str("topVolume"),
            Self::TopGainers => serializer.serialize_str("topGainers"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ScannerWsMetaView {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "new" => Ok(Self::New),
            "trending" => Ok(Self::Trending),
            "topVolume" => Ok(Self::TopVolume),
            "topGainers" => Ok(Self::TopGainers),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ScannerWsMetaView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::New => write!(f, "new"),
            Self::Trending => write!(f, "trending"),
            Self::TopVolume => write!(f, "topVolume"),
            Self::TopGainers => write!(f, "topGainers"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
