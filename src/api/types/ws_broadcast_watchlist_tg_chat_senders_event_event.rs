pub use crate::prelude::*;

/// Identifies this frame as a Telegram chat sender-catalog broadcast. Always `WATCHLIST_TG_CHAT_SENDERS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastWatchlistTgChatSendersEventEvent {
    #[serde(rename = "WATCHLIST_TG_CHAT_SENDERS")]
    WatchlistTgChatSenders,
}
impl fmt::Display for WsBroadcastWatchlistTgChatSendersEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistTgChatSenders => "WATCHLIST_TG_CHAT_SENDERS",
        };
        write!(f, "{}", s)
    }
}
