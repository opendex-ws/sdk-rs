pub use crate::prelude::*;

/// Event type. Always `TOKEN_SAFETY`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTokenSafetyEventMessageEvent {
    #[serde(rename = "TOKEN_SAFETY")]
    TokenSafety,
}
impl fmt::Display for WsTokenSafetyEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenSafety => "TOKEN_SAFETY",
        };
        write!(f, "{}", s)
    }
}
