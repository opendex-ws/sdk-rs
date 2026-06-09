pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CallerSource {
    Builtin,
    Telegram,
    UserList,
    CopyTrade,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for CallerSource {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Builtin => serializer.serialize_str("BUILTIN"),
            Self::Telegram => serializer.serialize_str("TELEGRAM"),
            Self::UserList => serializer.serialize_str("USER_LIST"),
            Self::CopyTrade => serializer.serialize_str("COPY_TRADE"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for CallerSource {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "BUILTIN" => Ok(Self::Builtin),
            "TELEGRAM" => Ok(Self::Telegram),
            "USER_LIST" => Ok(Self::UserList),
            "COPY_TRADE" => Ok(Self::CopyTrade),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for CallerSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Builtin => write!(f, "BUILTIN"),
            Self::Telegram => write!(f, "TELEGRAM"),
            Self::UserList => write!(f, "USER_LIST"),
            Self::CopyTrade => write!(f, "COPY_TRADE"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
