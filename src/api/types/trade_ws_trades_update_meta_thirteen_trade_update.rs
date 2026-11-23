pub use crate::prelude::*;

/// Always `TRADE_CANCEL_CONFIRMED`, confirming that tracking for the affected trades has stopped. Remove any IDs in `removedTradeIds` from the client view; the accompanying detail reports `CANCEL` or `ABORT_ALL` and sets `trackingStopped` to `true`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsTradesUpdateMetaThirteenTradeUpdate {
    #[serde(rename = "TRADE_CANCEL_CONFIRMED")]
    TradeCancelConfirmed,
}
impl fmt::Display for TradeWsTradesUpdateMetaThirteenTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TradeCancelConfirmed => "TRADE_CANCEL_CONFIRMED",
        };
        write!(f, "{}", s)
    }
}
