pub use crate::prelude::*;

/// Wallet family livecursor topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastWatchlistFeedEventTopicSeven {
    #[serde(rename = "watchlist:wallets")]
    WatchlistWallets,
}
impl fmt::Display for WsBroadcastWatchlistFeedEventTopicSeven {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistWallets => "watchlist:wallets",
        };
        write!(f, "{}", s)
    }
}
