pub use crate::prelude::*;

/// WebSocket subscription topic for this frame. Always `bots:stats`, regardless of filters applied to the subscribed statistics.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastBotsStatsEventTopic {
    #[serde(rename = "bots:stats")]
    BotsStats,
}
impl fmt::Display for WsBroadcastBotsStatsEventTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BotsStats => "bots:stats",
        };
        write!(f, "{}", s)
    }
}
