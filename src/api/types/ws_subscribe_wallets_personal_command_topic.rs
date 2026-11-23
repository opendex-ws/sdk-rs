pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWalletsPersonalCommandTopic {
    #[serde(rename = "wallets:personal")]
    WalletsPersonal,
}
impl fmt::Display for WsSubscribeWalletsPersonalCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WalletsPersonal => "wallets:personal",
        };
        write!(f, "{}", s)
    }
}
