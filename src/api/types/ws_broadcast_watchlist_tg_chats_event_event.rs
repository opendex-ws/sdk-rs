pub use crate::prelude::*;

/// Identifies this frame as a Telegram chat catalog update; always `WATCHLIST_TG_CHATS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastWatchlistTgChatsEventEvent {
    #[serde(rename = "WATCHLIST_TG_CHATS")]
    WatchlistTgChats,
}
impl fmt::Display for WsBroadcastWatchlistTgChatsEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistTgChats => "WATCHLIST_TG_CHATS",
        };
        write!(f, "{}", s)
    }
}
