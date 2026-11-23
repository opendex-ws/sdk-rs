pub use crate::prelude::*;

/// List family catch-all topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastWatchlistUpdateEventTopicFive {
    #[serde(rename = "watchlist:lists")]
    WatchlistLists,
}
impl fmt::Display for WsBroadcastWatchlistUpdateEventTopicFive {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistLists => "watchlist:lists",
        };
        write!(f, "{}", s)
    }
}
