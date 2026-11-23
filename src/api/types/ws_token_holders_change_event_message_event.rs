pub use crate::prelude::*;

/// Event type. Always `TOKEN_HOLDERS_CHANGE`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTokenHoldersChangeEventMessageEvent {
    #[serde(rename = "TOKEN_HOLDERS_CHANGE")]
    TokenHoldersChange,
}
impl fmt::Display for WsTokenHoldersChangeEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenHoldersChange => "TOKEN_HOLDERS_CHANGE",
        };
        write!(f, "{}", s)
    }
}
