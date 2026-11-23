pub use crate::prelude::*;

/// Source to replace.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceFeedListsCommandSource {
    #[serde(rename = "feed.lists")]
    FeedLists,
}
impl fmt::Display for WsUpdateSourceFeedListsCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::FeedLists => "feed.lists",
        };
        write!(f, "{}", s)
    }
}
