pub use crate::prelude::*;

/// Source being replaced.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceFeedWalletsCommandSource {
    #[serde(rename = "feed.wallets")]
    FeedWallets,
}
impl fmt::Display for WsUpdateSourceFeedWalletsCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::FeedWallets => "feed.wallets",
        };
        write!(f, "{}", s)
    }
}
