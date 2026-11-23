pub use crate::prelude::*;

/// Event identifier for this frame; always `TRADER_RANKING`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTraderRankingEventEvent {
    #[serde(rename = "TRADER_RANKING")]
    TraderRanking,
}
impl fmt::Display for WsBroadcastTraderRankingEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TraderRanking => "TRADER_RANKING",
        };
        write!(f, "{}", s)
    }
}
