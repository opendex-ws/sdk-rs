pub use crate::prelude::*;

/// Identifies the page source binding to replace.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceTgChatSendersCommandSource {
    #[serde(rename = "tgChatSenders")]
    TgChatSenders,
}
impl fmt::Display for WsUpdateSourceTgChatSendersCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TgChatSenders => "tgChatSenders",
        };
        write!(f, "{}", s)
    }
}
