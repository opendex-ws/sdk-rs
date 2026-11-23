pub use crate::prelude::*;

/// Source to replace.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceFeedAllCommandSource {
    #[serde(rename = "feed.all")]
    FeedAll,
}
impl fmt::Display for WsUpdateSourceFeedAllCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::FeedAll => "feed.all",
        };
        write!(f, "{}", s)
    }
}
