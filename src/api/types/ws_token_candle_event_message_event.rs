pub use crate::prelude::*;

/// Event type. Always `TOKEN_CANDLE`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTokenCandleEventMessageEvent {
    #[serde(rename = "TOKEN_CANDLE")]
    TokenCandle,
}
impl fmt::Display for WsTokenCandleEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenCandle => "TOKEN_CANDLE",
        };
        write!(f, "{}", s)
    }
}
