pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWatchlistSourcesCallersCommandTopic {
    #[serde(rename = "watchlist:sources:callers")]
    WatchlistSourcesCallers,
}
impl fmt::Display for WsSubscribeWatchlistSourcesCallersCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistSourcesCallers => "watchlist:sources:callers",
        };
        write!(f, "{}", s)
    }
}
