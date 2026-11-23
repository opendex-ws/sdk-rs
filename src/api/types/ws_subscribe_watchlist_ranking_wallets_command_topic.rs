pub use crate::prelude::*;

/// Subscription topic. On an authenticated connection, use the fixed value `watchlist:ranking:wallets` to receive live wallet ranking updates as `WATCHLIST_RANKING` events.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWatchlistRankingWalletsCommandTopic {
    #[serde(rename = "watchlist:ranking:wallets")]
    WatchlistRankingWallets,
}
impl fmt::Display for WsSubscribeWatchlistRankingWalletsCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistRankingWallets => "watchlist:ranking:wallets",
        };
        write!(f, "{}", s)
    }
}
