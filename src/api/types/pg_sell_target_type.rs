pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PgSellTargetType {
    Multiple,
    Marketcap,
    Usd,
    Percentage,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PgSellTargetType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Multiple => serializer.serialize_str("MULTIPLE"),
            Self::Marketcap => serializer.serialize_str("MARKETCAP"),
            Self::Usd => serializer.serialize_str("USD"),
            Self::Percentage => serializer.serialize_str("PERCENTAGE"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PgSellTargetType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "MULTIPLE" => Ok(Self::Multiple),
            "MARKETCAP" => Ok(Self::Marketcap),
            "USD" => Ok(Self::Usd),
            "PERCENTAGE" => Ok(Self::Percentage),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PgSellTargetType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Multiple => write!(f, "MULTIPLE"),
            Self::Marketcap => write!(f, "MARKETCAP"),
            Self::Usd => write!(f, "USD"),
            Self::Percentage => write!(f, "PERCENTAGE"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
