pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeBotsTradesActiveCommandTopic {
    #[serde(rename = "bots:trades:active")]
    BotsTradesActive,
}
impl fmt::Display for WsSubscribeBotsTradesActiveCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BotsTradesActive => "bots:trades:active",
        };
        write!(f, "{}", s)
    }
}
