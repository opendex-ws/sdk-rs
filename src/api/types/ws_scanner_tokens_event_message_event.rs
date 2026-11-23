pub use crate::prelude::*;

/// Event type. Always `SCANNER_TOKENS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsScannerTokensEventMessageEvent {
    #[serde(rename = "SCANNER_TOKENS")]
    ScannerTokens,
}
impl fmt::Display for WsScannerTokensEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ScannerTokens => "SCANNER_TOKENS",
        };
        write!(f, "{}", s)
    }
}
