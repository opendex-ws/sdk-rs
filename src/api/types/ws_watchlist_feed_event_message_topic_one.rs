pub use crate::prelude::*;

/// Caller family livecursor topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsWatchlistFeedEventMessageTopicOne {
    #[serde(rename = "watchlist:callers")]
    WatchlistCallers,
}
impl fmt::Display for WsWatchlistFeedEventMessageTopicOne {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistCallers => "watchlist:callers",
        };
        write!(f, "{}", s)
    }
}
