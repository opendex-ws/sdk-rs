pub use crate::prelude::*;

/// Identifies this WebSocket command as a subscription request. Set to `subscribe`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeTokenSwapsCommandType {
    #[serde(rename = "subscribe")]
    Subscribe,
}
impl fmt::Display for WsSubscribeTokenSwapsCommandType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Subscribe => "subscribe",
        };
        write!(f, "{}", s)
    }
}
