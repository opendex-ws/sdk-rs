pub use crate::prelude::*;

/// Event type. Always `WATCHLIST_TG_CHAT_SENDERS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsWatchlistTgChatSendersEventMessageEvent {
    #[serde(rename = "WATCHLIST_TG_CHAT_SENDERS")]
    WatchlistTgChatSenders,
}
impl fmt::Display for WsWatchlistTgChatSendersEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistTgChatSenders => "WATCHLIST_TG_CHAT_SENDERS",
        };
        write!(f, "{}", s)
    }
}
