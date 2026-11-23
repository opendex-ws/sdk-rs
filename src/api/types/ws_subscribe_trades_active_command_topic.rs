pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeTradesActiveCommandTopic {
    #[serde(rename = "trades:active")]
    TradesActive,
}
impl fmt::Display for WsSubscribeTradesActiveCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TradesActive => "trades:active",
        };
        write!(f, "{}", s)
    }
}
