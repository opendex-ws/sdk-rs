pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WatchlistType {
    TelegramConnection,
    UserList,
    CopyTrade,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WatchlistType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::TelegramConnection => serializer.serialize_str("TELEGRAM_CONNECTION"),
            Self::UserList => serializer.serialize_str("USER_LIST"),
            Self::CopyTrade => serializer.serialize_str("COPY_TRADE"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WatchlistType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "TELEGRAM_CONNECTION" => Ok(Self::TelegramConnection),
            "USER_LIST" => Ok(Self::UserList),
            "COPY_TRADE" => Ok(Self::CopyTrade),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WatchlistType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TelegramConnection => write!(f, "TELEGRAM_CONNECTION"),
            Self::UserList => write!(f, "USER_LIST"),
            Self::CopyTrade => write!(f, "COPY_TRADE"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
