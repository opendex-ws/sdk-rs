pub use crate::prelude::*;

/// The confirmed trade lifecycle action represented by this frame. The value is always `TRADE_ABORT_CONFIRMED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeAbortConfirmedUserTradeUpdateEventMetaTradeUpdate {
    #[serde(rename = "TRADE_ABORT_CONFIRMED")]
    TradeAbortConfirmed,
}
impl fmt::Display for WsBroadcastTradeAbortConfirmedUserTradeUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TradeAbortConfirmed => "TRADE_ABORT_CONFIRMED",
        };
        write!(f, "{}", s)
    }
}
