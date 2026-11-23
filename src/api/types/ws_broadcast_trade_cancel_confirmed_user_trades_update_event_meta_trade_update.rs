pub use crate::prelude::*;

/// Always `TRADE_CANCEL_CONFIRMED`, identifying the trade lifecycle update represented by this frame.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeCancelConfirmedUserTradesUpdateEventMetaTradeUpdate {
    #[serde(rename = "TRADE_CANCEL_CONFIRMED")]
    TradeCancelConfirmed,
}
impl fmt::Display for WsBroadcastTradeCancelConfirmedUserTradesUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TradeCancelConfirmed => "TRADE_CANCEL_CONFIRMED",
        };
        write!(f, "{}", s)
    }
}
