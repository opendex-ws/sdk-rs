pub use crate::prelude::*;

/// Event type. Always `WATCHLIST_RANKING`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsWatchlistRankingEventMessageEvent {
    #[serde(rename = "WATCHLIST_RANKING")]
    WatchlistRanking,
}
impl fmt::Display for WsWatchlistRankingEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistRanking => "WATCHLIST_RANKING",
        };
        write!(f, "{}", s)
    }
}
