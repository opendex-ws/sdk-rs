pub use crate::prelude::*;

/// Subscription command type. Set to `subscribe`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeTraderTokenPnlDetailCommandType {
    #[serde(rename = "subscribe")]
    Subscribe,
}
impl fmt::Display for WsSubscribeTraderTokenPnlDetailCommandType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Subscribe => "subscribe",
        };
        write!(f, "{}", s)
    }
}
