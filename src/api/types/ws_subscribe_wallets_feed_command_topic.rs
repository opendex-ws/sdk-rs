pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWalletsFeedCommandTopic {
    #[serde(rename = "wallets:feed")]
    WalletsFeed,
}
impl fmt::Display for WsSubscribeWalletsFeedCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WalletsFeed => "wallets:feed",
        };
        write!(f, "{}", s)
    }
}
