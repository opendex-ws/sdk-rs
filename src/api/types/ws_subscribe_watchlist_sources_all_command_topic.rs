pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWatchlistSourcesAllCommandTopic {
    #[serde(rename = "watchlist:sources:all")]
    WatchlistSourcesAll,
}
impl fmt::Display for WsSubscribeWatchlistSourcesAllCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistSourcesAll => "watchlist:sources:all",
        };
        write!(f, "{}", s)
    }
}
