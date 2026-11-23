pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribePageMemepoolCommandTopic {
    #[serde(rename = "page:memepool")]
    PageMemepool,
}
impl fmt::Display for WsSubscribePageMemepoolCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::PageMemepool => "page:memepool",
        };
        write!(f, "{}", s)
    }
}
