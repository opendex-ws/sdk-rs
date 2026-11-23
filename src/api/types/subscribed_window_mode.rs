pub use crate::prelude::*;

/// Indicates whether a subscribed window is fixed (`fixed`) or live (`live`).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SubscribedWindowMode {
    Fixed,
    Live,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SubscribedWindowMode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Fixed => serializer.serialize_str("fixed"),
            Self::Live => serializer.serialize_str("live"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SubscribedWindowMode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "fixed" => Ok(Self::Fixed),
            "live" => Ok(Self::Live),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SubscribedWindowMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fixed => write!(f, "fixed"),
            Self::Live => write!(f, "live"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
