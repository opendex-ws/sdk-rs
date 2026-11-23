pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeScannerTrenchesCommandTopic {
    #[serde(rename = "scanner:trenches")]
    ScannerTrenches,
}
impl fmt::Display for WsSubscribeScannerTrenchesCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ScannerTrenches => "scanner:trenches",
        };
        write!(f, "{}", s)
    }
}
