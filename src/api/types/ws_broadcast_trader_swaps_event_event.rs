pub use crate::prelude::*;

/// Event name for this broadcast frame; always `TRADER_SWAPS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTraderSwapsEventEvent {
    #[serde(rename = "TRADER_SWAPS")]
    TraderSwaps,
}
impl fmt::Display for WsBroadcastTraderSwapsEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TraderSwaps => "TRADER_SWAPS",
        };
        write!(f, "{}", s)
    }
}
