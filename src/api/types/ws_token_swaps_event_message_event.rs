pub use crate::prelude::*;

/// Event type. Always `TOKEN_SWAPS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTokenSwapsEventMessageEvent {
    #[serde(rename = "TOKEN_SWAPS")]
    TokenSwaps,
}
impl fmt::Display for WsTokenSwapsEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenSwaps => "TOKEN_SWAPS",
        };
        write!(f, "{}", s)
    }
}
