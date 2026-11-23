pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWalletsThesisPersonalCommandTopic {
    #[serde(rename = "wallets:thesis:personal")]
    WalletsThesisPersonal,
}
impl fmt::Display for WsSubscribeWalletsThesisPersonalCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WalletsThesisPersonal => "wallets:thesis:personal",
        };
        write!(f, "{}", s)
    }
}
