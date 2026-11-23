pub use crate::prelude::*;

/// WebSocket topic to subscribe to; must be `watchlist:tg`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWatchlistTgCommandTopic {
    #[serde(rename = "watchlist:tg")]
    WatchlistTg,
}
impl fmt::Display for WsSubscribeWatchlistTgCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistTg => "watchlist:tg",
        };
        write!(f, "{}", s)
    }
}
