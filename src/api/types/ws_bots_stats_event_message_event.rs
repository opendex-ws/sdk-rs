pub use crate::prelude::*;

/// Event type. Always `BOTS_STATS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBotsStatsEventMessageEvent {
    #[serde(rename = "BOTS_STATS")]
    BotsStats,
}
impl fmt::Display for WsBotsStatsEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BotsStats => "BOTS_STATS",
        };
        write!(f, "{}", s)
    }
}
