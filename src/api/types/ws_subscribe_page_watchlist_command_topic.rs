pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribePageWatchlistCommandTopic {
    #[serde(rename = "page:watchlist")]
    PageWatchlist,
}
impl fmt::Display for WsSubscribePageWatchlistCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::PageWatchlist => "page:watchlist",
        };
        write!(f, "{}", s)
    }
}
