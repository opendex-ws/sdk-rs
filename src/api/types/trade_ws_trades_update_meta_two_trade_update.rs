pub use crate::prelude::*;

/// Event code for submission of a buy swap: `BUY_SUBMITTED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsTradesUpdateMetaTwoTradeUpdate {
    #[serde(rename = "BUY_SUBMITTED")]
    BuySubmitted,
}
impl fmt::Display for TradeWsTradesUpdateMetaTwoTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BuySubmitted => "BUY_SUBMITTED",
        };
        write!(f, "{}", s)
    }
}
