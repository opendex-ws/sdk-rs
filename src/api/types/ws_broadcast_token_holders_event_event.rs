pub use crate::prelude::*;

/// Event name for a token-holders broadcast frame. Always `TOKEN_HOLDERS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTokenHoldersEventEvent {
    #[serde(rename = "TOKEN_HOLDERS")]
    TokenHolders,
}
impl fmt::Display for WsBroadcastTokenHoldersEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenHolders => "TOKEN_HOLDERS",
        };
        write!(f, "{}", s)
    }
}
