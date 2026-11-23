pub use crate::prelude::*;

/// Identifies the confirmed trade lifecycle action represented by this frame. This value is `TRADE_ABORT_CONFIRMED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeAbortConfirmedUserTradesUpdateEventMetaTradeUpdate {
    #[serde(rename = "TRADE_ABORT_CONFIRMED")]
    TradeAbortConfirmed,
}
impl fmt::Display for WsBroadcastTradeAbortConfirmedUserTradesUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TradeAbortConfirmed => "TRADE_ABORT_CONFIRMED",
        };
        write!(f, "{}", s)
    }
}
