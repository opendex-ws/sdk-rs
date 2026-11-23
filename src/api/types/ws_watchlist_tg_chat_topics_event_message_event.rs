pub use crate::prelude::*;

/// Event type. Always `WATCHLIST_TG_CHAT_TOPICS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsWatchlistTgChatTopicsEventMessageEvent {
    #[serde(rename = "WATCHLIST_TG_CHAT_TOPICS")]
    WatchlistTgChatTopics,
}
impl fmt::Display for WsWatchlistTgChatTopicsEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistTgChatTopics => "WATCHLIST_TG_CHAT_TOPICS",
        };
        write!(f, "{}", s)
    }
}
