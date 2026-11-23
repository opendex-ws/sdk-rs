pub use crate::prelude::*;

/// Event type. Always `WATCHLIST_FEED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsWatchlistFeedEventMessageEvent {
    #[serde(rename = "WATCHLIST_FEED")]
    WatchlistFeed,
}
impl fmt::Display for WsWatchlistFeedEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistFeed => "WATCHLIST_FEED",
        };
        write!(f, "{}", s)
    }
}
