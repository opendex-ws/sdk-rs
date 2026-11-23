pub use crate::prelude::*;

/// Event type. Always `TRADER_SWAPS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTraderSwapsEventMessageEvent {
    #[serde(rename = "TRADER_SWAPS")]
    TraderSwaps,
}
impl fmt::Display for WsTraderSwapsEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TraderSwaps => "TRADER_SWAPS",
        };
        write!(f, "{}", s)
    }
}
