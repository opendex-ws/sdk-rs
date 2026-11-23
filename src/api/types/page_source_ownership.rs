pub use crate::prelude::*;

/// Identifies whether a page source is composed as part of the page (`parent`) or retained as a shared source (`shared`).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PageSourceOwnership {
    Parent,
    Shared,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PageSourceOwnership {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Parent => serializer.serialize_str("parent"),
            Self::Shared => serializer.serialize_str("shared"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PageSourceOwnership {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "parent" => Ok(Self::Parent),
            "shared" => Ok(Self::Shared),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PageSourceOwnership {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parent => write!(f, "parent"),
            Self::Shared => write!(f, "shared"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
