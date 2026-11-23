pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribePageWalletCommandTopic {
    #[serde(rename = "page:wallet")]
    PageWallet,
}
impl fmt::Display for WsSubscribePageWalletCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::PageWallet => "page:wallet",
        };
        write!(f, "{}", s)
    }
}
