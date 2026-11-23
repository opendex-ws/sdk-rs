pub use crate::prelude::*;

/// Event discriminator, always `TRADER_TOKEN_SWAPS` for this frame type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTraderTokenSwapsEventEvent {
    #[serde(rename = "TRADER_TOKEN_SWAPS")]
    TraderTokenSwaps,
}
impl fmt::Display for WsBroadcastTraderTokenSwapsEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TraderTokenSwaps => "TRADER_TOKEN_SWAPS",
        };
        write!(f, "{}", s)
    }
}
