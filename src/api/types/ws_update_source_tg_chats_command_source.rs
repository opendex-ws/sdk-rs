pub use crate::prelude::*;

/// Selects the Telegram chats source being replaced.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceTgChatsCommandSource {
    #[serde(rename = "tgChats")]
    TgChats,
}
impl fmt::Display for WsUpdateSourceTgChatsCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TgChats => "tgChats",
        };
        write!(f, "{}", s)
    }
}
