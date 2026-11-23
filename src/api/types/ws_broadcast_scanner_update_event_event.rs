pub use crate::prelude::*;

/// Always `SCANNER_UPDATE` for this broadcast frame.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastScannerUpdateEventEvent {
    #[serde(rename = "SCANNER_UPDATE")]
    ScannerUpdate,
}
impl fmt::Display for WsBroadcastScannerUpdateEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ScannerUpdate => "SCANNER_UPDATE",
        };
        write!(f, "{}", s)
    }
}
