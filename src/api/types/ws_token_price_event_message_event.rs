pub use crate::prelude::*;

/// Event type. Always `TOKEN_PRICE`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTokenPriceEventMessageEvent {
    #[serde(rename = "TOKEN_PRICE")]
    TokenPrice,
}
impl fmt::Display for WsTokenPriceEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenPrice => "TOKEN_PRICE",
        };
        write!(f, "{}", s)
    }
}
