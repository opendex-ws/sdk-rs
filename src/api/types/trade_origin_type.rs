pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TradeOriginType {
    Manual,
    Autobuy,
    Copytrade,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TradeOriginType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Manual => serializer.serialize_str("MANUAL"),
            Self::Autobuy => serializer.serialize_str("AUTOBUY"),
            Self::Copytrade => serializer.serialize_str("COPYTRADE"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TradeOriginType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "MANUAL" => Ok(Self::Manual),
            "AUTOBUY" => Ok(Self::Autobuy),
            "COPYTRADE" => Ok(Self::Copytrade),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TradeOriginType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Manual => write!(f, "MANUAL"),
            Self::Autobuy => write!(f, "AUTOBUY"),
            Self::Copytrade => write!(f, "COPYTRADE"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
