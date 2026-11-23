pub use crate::prelude::*;

/// Identifies the Telegram chat event represented by an action.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TgActionKind {
    UserJoinedChat,
    UserLeftChat,
    ChatTitleWasEdited,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TgActionKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::UserJoinedChat => serializer.serialize_str("USER_JOINED_CHAT"),
            Self::UserLeftChat => serializer.serialize_str("USER_LEFT_CHAT"),
            Self::ChatTitleWasEdited => serializer.serialize_str("CHAT_TITLE_WAS_EDITED"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TgActionKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "USER_JOINED_CHAT" => Ok(Self::UserJoinedChat),
            "USER_LEFT_CHAT" => Ok(Self::UserLeftChat),
            "CHAT_TITLE_WAS_EDITED" => Ok(Self::ChatTitleWasEdited),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TgActionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UserJoinedChat => write!(f, "USER_JOINED_CHAT"),
            Self::UserLeftChat => write!(f, "USER_LEFT_CHAT"),
            Self::ChatTitleWasEdited => write!(f, "CHAT_TITLE_WAS_EDITED"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
