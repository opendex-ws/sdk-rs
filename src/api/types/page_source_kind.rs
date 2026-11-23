pub use crate::prelude::*;

/// Identifies the page source type: `topic` or `window`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PageSourceKind {
    Topic,
    Window,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PageSourceKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Topic => serializer.serialize_str("topic"),
            Self::Window => serializer.serialize_str("window"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PageSourceKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "topic" => Ok(Self::Topic),
            "window" => Ok(Self::Window),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PageSourceKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Topic => write!(f, "topic"),
            Self::Window => write!(f, "window"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
