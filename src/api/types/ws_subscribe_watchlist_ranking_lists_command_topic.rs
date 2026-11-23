pub use crate::prelude::*;

/// Fixed topic selecting authenticated live ranking updates for user watchlist lists. Set this value to `watchlist:ranking:lists`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWatchlistRankingListsCommandTopic {
    #[serde(rename = "watchlist:ranking:lists")]
    WatchlistRankingLists,
}
impl fmt::Display for WsSubscribeWatchlistRankingListsCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistRankingLists => "watchlist:ranking:lists",
        };
        write!(f, "{}", s)
    }
}
