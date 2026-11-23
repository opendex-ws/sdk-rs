pub use crate::prelude::*;

/// Identifies the subscription source whose parameters are being replaced.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceSourcesCallersCommandSource {
    #[serde(rename = "sources.callers")]
    SourcesCallers,
}
impl fmt::Display for WsUpdateSourceSourcesCallersCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SourcesCallers => "sources.callers",
        };
        write!(f, "{}", s)
    }
}
