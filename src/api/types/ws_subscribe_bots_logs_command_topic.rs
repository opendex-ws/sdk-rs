pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeBotsLogsCommandTopic {
    #[serde(rename = "bots:logs")]
    BotsLogs,
}
impl fmt::Display for WsSubscribeBotsLogsCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BotsLogs => "bots:logs",
        };
        write!(f, "{}", s)
    }
}
