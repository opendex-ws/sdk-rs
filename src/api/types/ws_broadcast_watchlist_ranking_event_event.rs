pub use crate::prelude::*;

/// Identifies this frame as a watchlist ranking update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastWatchlistRankingEventEvent {
    #[serde(rename = "WATCHLIST_RANKING")]
    WatchlistRanking,
}
impl fmt::Display for WsBroadcastWatchlistRankingEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistRanking => "WATCHLIST_RANKING",
        };
        write!(f, "{}", s)
    }
}
