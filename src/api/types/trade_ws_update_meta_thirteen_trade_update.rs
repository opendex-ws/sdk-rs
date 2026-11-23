pub use crate::prelude::*;

/// The literal value `TRADE_ABORT_CONFIRMED`, confirming that a trade abort was processed. The accompanying detail uses action `ABORT`, and trade tracking continues; clients should continue tracking the trade unless another update indicates otherwise.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsUpdateMetaThirteenTradeUpdate {
    #[serde(rename = "TRADE_ABORT_CONFIRMED")]
    TradeAbortConfirmed,
}
impl fmt::Display for TradeWsUpdateMetaThirteenTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TradeAbortConfirmed => "TRADE_ABORT_CONFIRMED",
        };
        write!(f, "{}", s)
    }
}
