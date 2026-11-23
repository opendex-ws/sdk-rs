pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeBotsListCommandTopic {
    #[serde(rename = "bots:list")]
    BotsList,
}
impl fmt::Display for WsSubscribeBotsListCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BotsList => "bots:list",
        };
        write!(f, "{}", s)
    }
}
