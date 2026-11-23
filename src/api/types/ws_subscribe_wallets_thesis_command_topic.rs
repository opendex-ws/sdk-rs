pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeWalletsThesisCommandTopic {
    #[serde(rename = "wallets:thesis")]
    WalletsThesis,
}
impl fmt::Display for WsSubscribeWalletsThesisCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WalletsThesis => "wallets:thesis",
        };
        write!(f, "{}", s)
    }
}
