pub use crate::prelude::*;

/// Global watchlist catch-all topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastWatchlistUpdateEventTopicZero {
    #[serde(rename = "watchlist:all")]
    WatchlistAll,
}
impl fmt::Display for WsBroadcastWatchlistUpdateEventTopicZero {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistAll => "watchlist:all",
        };
        write!(f, "{}", s)
    }
}
