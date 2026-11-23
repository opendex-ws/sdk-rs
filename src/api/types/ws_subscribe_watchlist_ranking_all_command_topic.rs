pub use crate::prelude::*;

/// Subscription topic. Set to `watchlist:ranking:all`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWatchlistRankingAllCommandTopic {
    #[serde(rename = "watchlist:ranking:all")]
    WatchlistRankingAll,
}
impl fmt::Display for WsSubscribeWatchlistRankingAllCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistRankingAll => "watchlist:ranking:all",
        };
        write!(f, "{}", s)
    }
}
