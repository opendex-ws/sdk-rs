pub use crate::prelude::*;

/// Event discriminator for this WebSocket frame; always `BOTS_STATS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastBotsStatsEventEvent {
    #[serde(rename = "BOTS_STATS")]
    BotsStats,
}
impl fmt::Display for WsBroadcastBotsStatsEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BotsStats => "BOTS_STATS",
        };
        write!(f, "{}", s)
    }
}
