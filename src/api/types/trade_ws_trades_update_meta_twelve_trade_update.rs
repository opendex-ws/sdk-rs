pub use crate::prelude::*;

/// Always `TRADE_ABORT_CONFIRMED`, indicating that the trade abort action was confirmed.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsTradesUpdateMetaTwelveTradeUpdate {
    #[serde(rename = "TRADE_ABORT_CONFIRMED")]
    TradeAbortConfirmed,
}
impl fmt::Display for TradeWsTradesUpdateMetaTwelveTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TradeAbortConfirmed => "TRADE_ABORT_CONFIRMED",
        };
        write!(f, "{}", s)
    }
}
