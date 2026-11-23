pub use crate::prelude::*;

/// Telegram chat category: `USER` for a user, `BOT` for a bot, `GROUP` for a group or supergroup, or `CHANNEL` for a channel.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TgChatType {
    Group,
    User,
    Bot,
    Channel,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TgChatType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Group => serializer.serialize_str("GROUP"),
            Self::User => serializer.serialize_str("USER"),
            Self::Bot => serializer.serialize_str("BOT"),
            Self::Channel => serializer.serialize_str("CHANNEL"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TgChatType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "GROUP" => Ok(Self::Group),
            "USER" => Ok(Self::User),
            "BOT" => Ok(Self::Bot),
            "CHANNEL" => Ok(Self::Channel),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TgChatType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Group => write!(f, "GROUP"),
            Self::User => write!(f, "USER"),
            Self::Bot => write!(f, "BOT"),
            Self::Channel => write!(f, "CHANNEL"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
