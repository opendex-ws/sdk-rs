pub use crate::prelude::*;

/// Fixed lifecycle value `TRADE_UPDATE_ERROR` identifying the failed trade update represented by this frame.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventMetaTradeUpdate {
    #[serde(rename = "TRADE_UPDATE_ERROR")]
    TradeUpdateError,
}
impl fmt::Display for WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TradeUpdateError => "TRADE_UPDATE_ERROR",
        };
        write!(f, "{}", s)
    }
}
