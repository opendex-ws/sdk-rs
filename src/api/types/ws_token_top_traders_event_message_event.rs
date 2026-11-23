pub use crate::prelude::*;

/// Event type. Always `TOKEN_TOP_TRADERS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTokenTopTradersEventMessageEvent {
    #[serde(rename = "TOKEN_TOP_TRADERS")]
    TokenTopTraders,
}
impl fmt::Display for WsTokenTopTradersEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenTopTraders => "TOKEN_TOP_TRADERS",
        };
        write!(f, "{}", s)
    }
}
