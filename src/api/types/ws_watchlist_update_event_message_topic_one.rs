pub use crate::prelude::*;

/// Caller family catch-all topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsWatchlistUpdateEventMessageTopicOne {
    #[serde(rename = "watchlist:callers")]
    WatchlistCallers,
}
impl fmt::Display for WsWatchlistUpdateEventMessageTopicOne {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistCallers => "watchlist:callers",
        };
        write!(f, "{}", s)
    }
}
