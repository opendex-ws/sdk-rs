pub use crate::prelude::*;

/// Subscription topic. Set this value to `bots:trades:completed`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeBotsTradesCompletedCommandTopic {
    #[serde(rename = "bots:trades:completed")]
    BotsTradesCompleted,
}
impl fmt::Display for WsSubscribeBotsTradesCompletedCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BotsTradesCompleted => "bots:trades:completed",
        };
        write!(f, "{}", s)
    }
}
