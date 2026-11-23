pub use crate::prelude::*;

/// Set to `watchlist:sources:tg` to subscribe to this topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWatchlistSourcesTgCommandTopic {
    #[serde(rename = "watchlist:sources:tg")]
    WatchlistSourcesTg,
}
impl fmt::Display for WsSubscribeWatchlistSourcesTgCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistSourcesTg => "watchlist:sources:tg",
        };
        write!(f, "{}", s)
    }
}
