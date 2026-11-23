pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MarketplaceMetricState {
    Pending,
    Ready,
    Stale,
    Unavailable,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for MarketplaceMetricState {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Pending => serializer.serialize_str("PENDING"),
            Self::Ready => serializer.serialize_str("READY"),
            Self::Stale => serializer.serialize_str("STALE"),
            Self::Unavailable => serializer.serialize_str("UNAVAILABLE"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for MarketplaceMetricState {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "PENDING" => Ok(Self::Pending),
            "READY" => Ok(Self::Ready),
            "STALE" => Ok(Self::Stale),
            "UNAVAILABLE" => Ok(Self::Unavailable),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for MarketplaceMetricState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pending => write!(f, "PENDING"),
            Self::Ready => write!(f, "READY"),
            Self::Stale => write!(f, "STALE"),
            Self::Unavailable => write!(f, "UNAVAILABLE"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
