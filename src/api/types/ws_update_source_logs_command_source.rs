pub use crate::prelude::*;

/// Identifies the replacement page source. This command accepts only `logs`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceLogsCommandSource {
    #[serde(rename = "logs")]
    Logs,
}
impl fmt::Display for WsUpdateSourceLogsCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Logs => "logs",
        };
        write!(f, "{}", s)
    }
}
