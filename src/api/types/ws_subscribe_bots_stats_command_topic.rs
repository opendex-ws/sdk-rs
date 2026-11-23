pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeBotsStatsCommandTopic {
    #[serde(rename = "bots:stats")]
    BotsStats,
}
impl fmt::Display for WsSubscribeBotsStatsCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BotsStats => "bots:stats",
        };
        write!(f, "{}", s)
    }
}
