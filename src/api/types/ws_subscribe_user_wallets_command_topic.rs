pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeUserWalletsCommandTopic {
    #[serde(rename = "user:wallets")]
    UserWallets,
}
impl fmt::Display for WsSubscribeUserWalletsCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserWallets => "user:wallets",
        };
        write!(f, "{}", s)
    }
}
