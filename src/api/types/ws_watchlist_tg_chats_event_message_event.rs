pub use crate::prelude::*;

/// Event type. Always `WATCHLIST_TG_CHATS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsWatchlistTgChatsEventMessageEvent {
    #[serde(rename = "WATCHLIST_TG_CHATS")]
    WatchlistTgChats,
}
impl fmt::Display for WsWatchlistTgChatsEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistTgChats => "WATCHLIST_TG_CHATS",
        };
        write!(f, "{}", s)
    }
}
