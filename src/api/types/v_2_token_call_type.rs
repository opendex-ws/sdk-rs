pub use crate::prelude::*;

/// API-facing subset of `TokenCallType`. Excludes legacy `Twitter` and `Discord` variants
/// and renames `USER_FILTER` to `USER_LIST`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum V2TokenCallType {
    Algo,
    UserList,
    Call,
    TelegramConnection,
    CopyTrade,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for V2TokenCallType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Algo => serializer.serialize_str("ALGO"),
            Self::UserList => serializer.serialize_str("USER_LIST"),
            Self::Call => serializer.serialize_str("CALL"),
            Self::TelegramConnection => serializer.serialize_str("TELEGRAM_CONNECTION"),
            Self::CopyTrade => serializer.serialize_str("COPY_TRADE"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for V2TokenCallType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "ALGO" => Ok(Self::Algo),
            "USER_LIST" => Ok(Self::UserList),
            "CALL" => Ok(Self::Call),
            "TELEGRAM_CONNECTION" => Ok(Self::TelegramConnection),
            "COPY_TRADE" => Ok(Self::CopyTrade),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for V2TokenCallType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Algo => write!(f, "ALGO"),
            Self::UserList => write!(f, "USER_LIST"),
            Self::Call => write!(f, "CALL"),
            Self::TelegramConnection => write!(f, "TELEGRAM_CONNECTION"),
            Self::CopyTrade => write!(f, "COPY_TRADE"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
