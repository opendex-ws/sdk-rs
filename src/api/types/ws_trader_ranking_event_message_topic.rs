pub use crate::prelude::*;

/// Public trader ranking livecursor topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTraderRankingEventMessageTopic {
    #[serde(rename = "traders:ranking")]
    TradersRanking,
}
impl fmt::Display for WsTraderRankingEventMessageTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TradersRanking => "traders:ranking",
        };
        write!(f, "{}", s)
    }
}
