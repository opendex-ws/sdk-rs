pub use crate::prelude::*;

/// The literal value `TRADE_CANCEL_CONFIRMED`, confirming that trade cancellation or tracking termination was processed. The accompanying detail reports `trackingStopped: true`, provides the cancellation action (`CANCEL` or `ABORT_ALL`), and supplies the trade IDs to remove through `removedTradeIds`; no trade object is included.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsUpdateMetaFourteenTradeUpdate {
    #[serde(rename = "TRADE_CANCEL_CONFIRMED")]
    TradeCancelConfirmed,
}
impl fmt::Display for TradeWsUpdateMetaFourteenTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TradeCancelConfirmed => "TRADE_CANCEL_CONFIRMED",
        };
        write!(f, "{}", s)
    }
}
