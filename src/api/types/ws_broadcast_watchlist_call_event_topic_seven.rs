pub use crate::prelude::*;

/// Wallet family catch-all topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastWatchlistCallEventTopicSeven {
    #[serde(rename = "watchlist:wallets")]
    WatchlistWallets,
}
impl fmt::Display for WsBroadcastWatchlistCallEventTopicSeven {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistWallets => "watchlist:wallets",
        };
        write!(f, "{}", s)
    }
}
