pub use crate::prelude::*;

/// TG family catch-all topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsWatchlistCallEventMessageTopicThree {
    #[serde(rename = "watchlist:tg")]
    WatchlistTg,
}
impl fmt::Display for WsWatchlistCallEventMessageTopicThree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistTg => "watchlist:tg",
        };
        write!(f, "{}", s)
    }
}
