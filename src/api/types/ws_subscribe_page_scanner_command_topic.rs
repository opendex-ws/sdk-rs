pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribePageScannerCommandTopic {
    #[serde(rename = "page:scanner")]
    PageScanner,
}
impl fmt::Display for WsSubscribePageScannerCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::PageScanner => "page:scanner",
        };
        write!(f, "{}", s)
    }
}
