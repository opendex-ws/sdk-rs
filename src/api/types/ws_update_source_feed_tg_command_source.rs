pub use crate::prelude::*;

/// Data source being replaced; this command accepts only `feed.tg`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceFeedTgCommandSource {
    #[serde(rename = "feed.tg")]
    FeedTg,
}
impl fmt::Display for WsUpdateSourceFeedTgCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::FeedTg => "feed.tg",
        };
        write!(f, "{}", s)
    }
}
