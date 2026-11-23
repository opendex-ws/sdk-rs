pub use crate::prelude::*;

/// Why the page source failed: `unauthorized`, `notFound`, `dependencyUnavailable`, `timeout`, or `internal` (any other operational failure).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PageSourceFailureReason {
    Unauthorized,
    NotFound,
    DependencyUnavailable,
    Timeout,
    Internal,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PageSourceFailureReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Unauthorized => serializer.serialize_str("unauthorized"),
            Self::NotFound => serializer.serialize_str("notFound"),
            Self::DependencyUnavailable => serializer.serialize_str("dependencyUnavailable"),
            Self::Timeout => serializer.serialize_str("timeout"),
            Self::Internal => serializer.serialize_str("internal"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PageSourceFailureReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "unauthorized" => Ok(Self::Unauthorized),
            "notFound" => Ok(Self::NotFound),
            "dependencyUnavailable" => Ok(Self::DependencyUnavailable),
            "timeout" => Ok(Self::Timeout),
            "internal" => Ok(Self::Internal),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PageSourceFailureReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unauthorized => write!(f, "unauthorized"),
            Self::NotFound => write!(f, "notFound"),
            Self::DependencyUnavailable => write!(f, "dependencyUnavailable"),
            Self::Timeout => write!(f, "timeout"),
            Self::Internal => write!(f, "internal"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
