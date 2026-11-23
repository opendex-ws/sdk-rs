pub use crate::prelude::*;

/// Always identifies the represented Trading lifecycle as `TRADE_CANCEL_CONFIRMED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeCancelConfirmedUserTradeUpdateEventMetaTradeUpdate {
    #[serde(rename = "TRADE_CANCEL_CONFIRMED")]
    TradeCancelConfirmed,
}
impl fmt::Display for WsBroadcastTradeCancelConfirmedUserTradeUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TradeCancelConfirmed => "TRADE_CANCEL_CONFIRMED",
        };
        write!(f, "{}", s)
    }
}
