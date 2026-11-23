pub use crate::prelude::*;

/// WebSocket topic to subscribe to; must be `watchlist:lists`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWatchlistListsCommandTopic {
    #[serde(rename = "watchlist:lists")]
    WatchlistLists,
}
impl fmt::Display for WsSubscribeWatchlistListsCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistLists => "watchlist:lists",
        };
        write!(f, "{}", s)
    }
}
