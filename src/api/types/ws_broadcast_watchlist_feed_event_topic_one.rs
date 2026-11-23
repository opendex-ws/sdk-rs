pub use crate::prelude::*;

/// Caller family livecursor topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastWatchlistFeedEventTopicOne {
    #[serde(rename = "watchlist:callers")]
    WatchlistCallers,
}
impl fmt::Display for WsBroadcastWatchlistFeedEventTopicOne {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistCallers => "watchlist:callers",
        };
        write!(f, "{}", s)
    }
}
