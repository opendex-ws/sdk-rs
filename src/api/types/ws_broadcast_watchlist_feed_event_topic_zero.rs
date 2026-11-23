pub use crate::prelude::*;

/// Global watchlist livecursor topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastWatchlistFeedEventTopicZero {
    #[serde(rename = "watchlist:all")]
    WatchlistAll,
}
impl fmt::Display for WsBroadcastWatchlistFeedEventTopicZero {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistAll => "watchlist:all",
        };
        write!(f, "{}", s)
    }
}
