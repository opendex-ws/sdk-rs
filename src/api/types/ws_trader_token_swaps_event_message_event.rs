pub use crate::prelude::*;

/// Event type. Always `TRADER_TOKEN_SWAPS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTraderTokenSwapsEventMessageEvent {
    #[serde(rename = "TRADER_TOKEN_SWAPS")]
    TraderTokenSwaps,
}
impl fmt::Display for WsTraderTokenSwapsEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TraderTokenSwaps => "TRADER_TOKEN_SWAPS",
        };
        write!(f, "{}", s)
    }
}
