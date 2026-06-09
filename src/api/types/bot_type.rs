pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BotType {
    CopyTrade,
    AutoBuy,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for BotType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::CopyTrade => serializer.serialize_str("COPY_TRADE"),
            Self::AutoBuy => serializer.serialize_str("AUTO_BUY"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for BotType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "COPY_TRADE" => Ok(Self::CopyTrade),
            "AUTO_BUY" => Ok(Self::AutoBuy),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for BotType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CopyTrade => write!(f, "COPY_TRADE"),
            Self::AutoBuy => write!(f, "AUTO_BUY"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
