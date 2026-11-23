pub use crate::prelude::*;

/// Event discriminator for trader overview WebSocket frames; always `TRADER_OVERVIEW`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTraderOverviewEventEvent {
    #[serde(rename = "TRADER_OVERVIEW")]
    TraderOverview,
}
impl fmt::Display for WsBroadcastTraderOverviewEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TraderOverview => "TRADER_OVERVIEW",
        };
        write!(f, "{}", s)
    }
}
