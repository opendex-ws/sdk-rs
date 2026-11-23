pub use crate::prelude::*;

/// Event type. Always `SCANNER_UPDATE`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsScannerUpdateEventMessageEvent {
    #[serde(rename = "SCANNER_UPDATE")]
    ScannerUpdate,
}
impl fmt::Display for WsScannerUpdateEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ScannerUpdate => "SCANNER_UPDATE",
        };
        write!(f, "{}", s)
    }
}
