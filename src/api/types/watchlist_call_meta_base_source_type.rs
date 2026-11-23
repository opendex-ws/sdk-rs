pub use crate::prelude::*;

/// What made the call: a built-in caller, a Telegram chat, a user list, or a copy-trade wallet.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WatchlistCallMetaBaseSourceType {
    Integration,
    Caller,
    Tg,
    List,
    Wallet,
    Thesis,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WatchlistCallMetaBaseSourceType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Integration => serializer.serialize_str("INTEGRATION"),
            Self::Caller => serializer.serialize_str("CALLER"),
            Self::Tg => serializer.serialize_str("TG"),
            Self::List => serializer.serialize_str("LIST"),
            Self::Wallet => serializer.serialize_str("WALLET"),
            Self::Thesis => serializer.serialize_str("THESIS"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WatchlistCallMetaBaseSourceType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "INTEGRATION" => Ok(Self::Integration),
            "CALLER" => Ok(Self::Caller),
            "TG" => Ok(Self::Tg),
            "LIST" => Ok(Self::List),
            "WALLET" => Ok(Self::Wallet),
            "THESIS" => Ok(Self::Thesis),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WatchlistCallMetaBaseSourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Integration => write!(f, "INTEGRATION"),
            Self::Caller => write!(f, "CALLER"),
            Self::Tg => write!(f, "TG"),
            Self::List => write!(f, "LIST"),
            Self::Wallet => write!(f, "WALLET"),
            Self::Thesis => write!(f, "THESIS"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
