pub use crate::prelude::*;

/// Identifies this frame as a token price update; always `TOKEN_PRICE`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTokenPriceEventEvent {
    #[serde(rename = "TOKEN_PRICE")]
    TokenPrice,
}
impl fmt::Display for WsBroadcastTokenPriceEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenPrice => "TOKEN_PRICE",
        };
        write!(f, "{}", s)
    }
}
