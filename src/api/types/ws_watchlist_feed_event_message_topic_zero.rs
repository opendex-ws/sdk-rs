pub use crate::prelude::*;

/// Global watchlist livecursor topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsWatchlistFeedEventMessageTopicZero {
    #[serde(rename = "watchlist:all")]
    WatchlistAll,
}
impl fmt::Display for WsWatchlistFeedEventMessageTopicZero {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistAll => "watchlist:all",
        };
        write!(f, "{}", s)
    }
}
