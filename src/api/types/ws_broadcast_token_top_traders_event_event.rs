pub use crate::prelude::*;

/// Identifies this frame as a token top-traders update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTokenTopTradersEventEvent {
    #[serde(rename = "TOKEN_TOP_TRADERS")]
    TokenTopTraders,
}
impl fmt::Display for WsBroadcastTokenTopTradersEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TokenTopTraders => "TOKEN_TOP_TRADERS",
        };
        write!(f, "{}", s)
    }
}
