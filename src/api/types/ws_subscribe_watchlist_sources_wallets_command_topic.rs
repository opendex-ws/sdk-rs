pub use crate::prelude::*;

/// Subscription topic. Wallet source subscriptions require authentication.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWatchlistSourcesWalletsCommandTopic {
    #[serde(rename = "watchlist:sources:wallets")]
    WatchlistSourcesWallets,
}
impl fmt::Display for WsSubscribeWatchlistSourcesWalletsCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistSourcesWallets => "watchlist:sources:wallets",
        };
        write!(f, "{}", s)
    }
}
