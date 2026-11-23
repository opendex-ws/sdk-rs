pub use crate::prelude::*;

/// Aggregate bot statistics topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBotsStatsEventMessageTopic {
    #[serde(rename = "bots:stats")]
    BotsStats,
}
impl fmt::Display for WsBotsStatsEventMessageTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BotsStats => "bots:stats",
        };
        write!(f, "{}", s)
    }
}
