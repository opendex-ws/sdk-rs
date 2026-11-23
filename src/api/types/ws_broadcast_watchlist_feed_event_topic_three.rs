pub use crate::prelude::*;

/// TG family livecursor topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastWatchlistFeedEventTopicThree {
    #[serde(rename = "watchlist:tg")]
    WatchlistTg,
}
impl fmt::Display for WsBroadcastWatchlistFeedEventTopicThree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistTg => "watchlist:tg",
        };
        write!(f, "{}", s)
    }
}
