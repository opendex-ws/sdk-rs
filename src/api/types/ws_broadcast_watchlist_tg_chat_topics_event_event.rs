pub use crate::prelude::*;

/// Always `WATCHLIST_TG_CHAT_TOPICS`; identifies this frame as a Telegram forum-topic catalog broadcast.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastWatchlistTgChatTopicsEventEvent {
    #[serde(rename = "WATCHLIST_TG_CHAT_TOPICS")]
    WatchlistTgChatTopics,
}
impl fmt::Display for WsBroadcastWatchlistTgChatTopicsEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistTgChatTopics => "WATCHLIST_TG_CHAT_TOPICS",
        };
        write!(f, "{}", s)
    }
}
