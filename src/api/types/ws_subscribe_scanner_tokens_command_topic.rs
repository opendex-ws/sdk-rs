pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeScannerTokensCommandTopic {
    #[serde(rename = "scanner:tokens")]
    ScannerTokens,
}
impl fmt::Display for WsSubscribeScannerTokensCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ScannerTokens => "scanner:tokens",
        };
        write!(f, "{}", s)
    }
}
