pub use crate::prelude::*;

/// Event type. Always `TRADER_RANKING`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTraderRankingEventMessageEvent {
    #[serde(rename = "TRADER_RANKING")]
    TraderRanking,
}
impl fmt::Display for WsTraderRankingEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TraderRanking => "TRADER_RANKING",
        };
        write!(f, "{}", s)
    }
}
