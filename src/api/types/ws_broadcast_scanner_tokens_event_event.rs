pub use crate::prelude::*;

/// Event name for this frame; always `SCANNER_TOKENS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastScannerTokensEventEvent {
    #[serde(rename = "SCANNER_TOKENS")]
    ScannerTokens,
}
impl fmt::Display for WsBroadcastScannerTokensEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ScannerTokens => "SCANNER_TOKENS",
        };
        write!(f, "{}", s)
    }
}
