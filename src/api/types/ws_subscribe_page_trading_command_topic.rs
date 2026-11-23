pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribePageTradingCommandTopic {
    #[serde(rename = "page:trading")]
    PageTrading,
}
impl fmt::Display for WsSubscribePageTradingCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::PageTrading => "page:trading",
        };
        write!(f, "{}", s)
    }
}
