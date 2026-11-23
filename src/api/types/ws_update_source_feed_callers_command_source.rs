pub use crate::prelude::*;

/// Identifies the source to replace; this command accepts only `feed.callers`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceFeedCallersCommandSource {
    #[serde(rename = "feed.callers")]
    FeedCallers,
}
impl fmt::Display for WsUpdateSourceFeedCallersCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::FeedCallers => "feed.callers",
        };
        write!(f, "{}", s)
    }
}
