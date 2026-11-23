pub use crate::prelude::*;

/// Wallet family catch-all topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastWatchlistUpdateEventTopicSeven {
    #[serde(rename = "watchlist:wallets")]
    WatchlistWallets,
}
impl fmt::Display for WsBroadcastWatchlistUpdateEventTopicSeven {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistWallets => "watchlist:wallets",
        };
        write!(f, "{}", s)
    }
}
