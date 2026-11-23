pub use crate::prelude::*;

/// Event type. Always `BOTS_LOGS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBotsLogsEventMessageEvent {
    #[serde(rename = "BOTS_LOGS")]
    BotsLogs,
}
impl fmt::Display for WsBotsLogsEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BotsLogs => "BOTS_LOGS",
        };
        write!(f, "{}", s)
    }
}
