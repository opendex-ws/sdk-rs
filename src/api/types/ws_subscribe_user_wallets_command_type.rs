pub use crate::prelude::*;

/// Command action.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeUserWalletsCommandType {
    #[serde(rename = "subscribe")]
    Subscribe,
}
impl fmt::Display for WsSubscribeUserWalletsCommandType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Subscribe => "subscribe",
        };
        write!(f, "{}", s)
    }
}
