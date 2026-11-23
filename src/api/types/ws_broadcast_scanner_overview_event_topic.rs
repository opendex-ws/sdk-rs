pub use crate::prelude::*;

/// Scanner market-statistics snapshot topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastScannerOverviewEventTopic {
    #[serde(rename = "scanner:stats")]
    ScannerStats,
}
impl fmt::Display for WsBroadcastScannerOverviewEventTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ScannerStats => "scanner:stats",
        };
        write!(f, "{}", s)
    }
}
