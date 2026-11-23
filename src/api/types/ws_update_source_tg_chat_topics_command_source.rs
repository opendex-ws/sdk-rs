pub use crate::prelude::*;

/// Source type to replace.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceTgChatTopicsCommandSource {
    #[serde(rename = "tgChatTopics")]
    TgChatTopics,
}
impl fmt::Display for WsUpdateSourceTgChatTopicsCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TgChatTopics => "tgChatTopics",
        };
        write!(f, "{}", s)
    }
}
