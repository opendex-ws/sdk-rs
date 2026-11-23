pub use crate::prelude::*;

/// Event type. Always `TOKEN_HOLDERS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTokenHoldersEventMessageEvent {
    #[serde(rename = "TOKEN_HOLDERS")]
    TokenHolders,
}
impl fmt::Display for WsTokenHoldersEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenHolders => "TOKEN_HOLDERS",
        };
        write!(f, "{}", s)
    }
}
