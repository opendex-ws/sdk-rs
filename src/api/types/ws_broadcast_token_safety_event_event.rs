pub use crate::prelude::*;

/// WebSocket event name for this frame; always `TOKEN_SAFETY`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTokenSafetyEventEvent {
    #[serde(rename = "TOKEN_SAFETY")]
    TokenSafety,
}
impl fmt::Display for WsBroadcastTokenSafetyEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenSafety => "TOKEN_SAFETY",
        };
        write!(f, "{}", s)
    }
}
