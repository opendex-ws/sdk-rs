pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeTwitterFeedCommandTopic {
    #[serde(rename = "twitter:feed")]
    TwitterFeed,
}
impl fmt::Display for WsSubscribeTwitterFeedCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TwitterFeed => "twitter:feed",
        };
        write!(f, "{}", s)
    }
}
