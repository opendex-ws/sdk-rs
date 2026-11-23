pub use crate::prelude::*;

/// Event type. Always `SCANNER_OVERVIEW`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastScannerOverviewEventEvent {
    #[serde(rename = "SCANNER_OVERVIEW")]
    ScannerOverview,
}
impl fmt::Display for WsBroadcastScannerOverviewEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ScannerOverview => "SCANNER_OVERVIEW",
        };
        write!(f, "{}", s)
    }
}
