pub use crate::prelude::*;

/// Identifies the public trader-ranking live subscription; always `traders:ranking`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTraderRankingEventTopic {
    #[serde(rename = "traders:ranking")]
    TradersRanking,
}
impl fmt::Display for WsBroadcastTraderRankingEventTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TradersRanking => "traders:ranking",
        };
        write!(f, "{}", s)
    }
}
