pub use crate::prelude::*;

/// Always `TOKEN_CANDLE` for this broadcast frame.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTokenCandleEventEvent {
    #[serde(rename = "TOKEN_CANDLE")]
    TokenCandle,
}
impl fmt::Display for WsBroadcastTokenCandleEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenCandle => "TOKEN_CANDLE",
        };
        write!(f, "{}", s)
    }
}
