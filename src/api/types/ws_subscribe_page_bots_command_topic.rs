pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribePageBotsCommandTopic {
    #[serde(rename = "page:bots")]
    PageBots,
}
impl fmt::Display for WsSubscribePageBotsCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::PageBots => "page:bots",
        };
        write!(f, "{}", s)
    }
}
