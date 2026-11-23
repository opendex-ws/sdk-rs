pub use crate::prelude::*;

/// Event code for submission of a sell swap: `SELL_SUBMITTED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsTradesUpdateMetaThreeTradeUpdate {
    #[serde(rename = "SELL_SUBMITTED")]
    SellSubmitted,
}
impl fmt::Display for TradeWsTradesUpdateMetaThreeTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SellSubmitted => "SELL_SUBMITTED",
        };
        write!(f, "{}", s)
    }
}
