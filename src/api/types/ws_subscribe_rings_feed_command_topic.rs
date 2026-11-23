pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeRingsFeedCommandTopic {
    #[serde(rename = "rings:feed")]
    RingsFeed,
}
impl fmt::Display for WsSubscribeRingsFeedCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::RingsFeed => "rings:feed",
        };
        write!(f, "{}", s)
    }
}
