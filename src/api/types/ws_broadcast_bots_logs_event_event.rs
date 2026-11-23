pub use crate::prelude::*;

/// Event discriminator for this WebSocket frame; always `BOTS_LOGS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastBotsLogsEventEvent {
    #[serde(rename = "BOTS_LOGS")]
    BotsLogs,
}
impl fmt::Display for WsBroadcastBotsLogsEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BotsLogs => "BOTS_LOGS",
        };
        write!(f, "{}", s)
    }
}
