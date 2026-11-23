pub use crate::prelude::*;

/// Set to the fixed value `watchlist:ranking:tg` to subscribe to Telegram-source ranking updates. This topic requires an authenticated WebSocket connection.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWatchlistRankingTgCommandTopic {
    #[serde(rename = "watchlist:ranking:tg")]
    WatchlistRankingTg,
}
impl fmt::Display for WsSubscribeWatchlistRankingTgCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistRankingTg => "watchlist:ranking:tg",
        };
        write!(f, "{}", s)
    }
}
