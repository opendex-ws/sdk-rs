pub use crate::prelude::*;

/// Topic to subscribe to; Invalid or unauthorized subscriptions return an error.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWatchlistTgChatsCommandTopic {
    #[serde(rename = "watchlist:tg_chats")]
    WatchlistTgChats,
}
impl fmt::Display for WsSubscribeWatchlistTgChatsCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistTgChats => "watchlist:tg_chats",
        };
        write!(f, "{}", s)
    }
}
