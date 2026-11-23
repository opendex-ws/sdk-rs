pub use crate::prelude::*;

/// Fixed event discriminator for a watchlist feed replacement snapshot: always `WATCHLIST_FEED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastWatchlistFeedEventEvent {
    #[serde(rename = "WATCHLIST_FEED")]
    WatchlistFeed,
}
impl fmt::Display for WsBroadcastWatchlistFeedEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistFeed => "WATCHLIST_FEED",
        };
        write!(f, "{}", s)
    }
}
