pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWatchlistAllCommandTopic {
    #[serde(rename = "watchlist:all")]
    WatchlistAll,
}
impl fmt::Display for WsSubscribeWatchlistAllCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistAll => "watchlist:all",
        };
        write!(f, "{}", s)
    }
}
