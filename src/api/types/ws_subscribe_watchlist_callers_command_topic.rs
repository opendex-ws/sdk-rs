pub use crate::prelude::*;

/// Subscription topic. Set this value to `watchlist:callers`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWatchlistCallersCommandTopic {
    #[serde(rename = "watchlist:callers")]
    WatchlistCallers,
}
impl fmt::Display for WsSubscribeWatchlistCallersCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistCallers => "watchlist:callers",
        };
        write!(f, "{}", s)
    }
}
