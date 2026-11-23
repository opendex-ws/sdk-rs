pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWatchlistSourcesListsCommandTopic {
    #[serde(rename = "watchlist:sources:lists")]
    WatchlistSourcesLists,
}
impl fmt::Display for WsSubscribeWatchlistSourcesListsCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistSourcesLists => "watchlist:sources:lists",
        };
        write!(f, "{}", s)
    }
}
