pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum OrderType {
    Market,
    Dip,
    Limit,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for OrderType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Market => serializer.serialize_str("MARKET"),
            Self::Dip => serializer.serialize_str("DIP"),
            Self::Limit => serializer.serialize_str("LIMIT"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for OrderType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "MARKET" => Ok(Self::Market),
            "DIP" => Ok(Self::Dip),
            "LIMIT" => Ok(Self::Limit),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for OrderType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Market => write!(f, "MARKET"),
            Self::Dip => write!(f, "DIP"),
            Self::Limit => write!(f, "LIMIT"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
