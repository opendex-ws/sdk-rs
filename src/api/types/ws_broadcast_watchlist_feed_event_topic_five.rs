pub use crate::prelude::*;

/// List family livecursor topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastWatchlistFeedEventTopicFive {
    #[serde(rename = "watchlist:lists")]
    WatchlistLists,
}
impl fmt::Display for WsBroadcastWatchlistFeedEventTopicFive {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistLists => "watchlist:lists",
        };
        write!(f, "{}", s)
    }
}
