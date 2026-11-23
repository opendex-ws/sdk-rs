pub use crate::prelude::*;

/// WebSocket subscription topic for watchlist ranking callers.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWatchlistRankingCallersCommandTopic {
    #[serde(rename = "watchlist:ranking:callers")]
    WatchlistRankingCallers,
}
impl fmt::Display for WsSubscribeWatchlistRankingCallersCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistRankingCallers => "watchlist:ranking:callers",
        };
        write!(f, "{}", s)
    }
}
