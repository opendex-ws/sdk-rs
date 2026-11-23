pub use crate::prelude::*;

/// Set this subscription topic to `scanner:lookup`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeScannerLookupCommandTopic {
    #[serde(rename = "scanner:lookup")]
    ScannerLookup,
}
impl fmt::Display for WsSubscribeScannerLookupCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ScannerLookup => "scanner:lookup",
        };
        write!(f, "{}", s)
    }
}
