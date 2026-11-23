pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWatchlistWalletsCommandTopic {
    #[serde(rename = "watchlist:wallets")]
    WatchlistWallets,
}
impl fmt::Display for WsSubscribeWatchlistWalletsCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WatchlistWallets => "watchlist:wallets",
        };
        write!(f, "{}", s)
    }
}
