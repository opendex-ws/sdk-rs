pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeScannerStatsCommandTopic {
    #[serde(rename = "scanner:stats")]
    ScannerStats,
}
impl fmt::Display for WsSubscribeScannerStatsCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ScannerStats => "scanner:stats",
        };
        write!(f, "{}", s)
    }
}
