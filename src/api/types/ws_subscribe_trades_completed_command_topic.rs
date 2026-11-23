pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeTradesCompletedCommandTopic {
    #[serde(rename = "trades:completed")]
    TradesCompleted,
}
impl fmt::Display for WsSubscribeTradesCompletedCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TradesCompleted => "trades:completed",
        };
        write!(f, "{}", s)
    }
}
