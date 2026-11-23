pub use crate::prelude::*;

/// Concrete Trading lifecycle represented by this broadcast frame.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUserTradesUpdateEventMessageMetaTradeUpdate {
    #[serde(rename = "TRADE_CANCEL_CONFIRMED")]
    TradeCancelConfirmed,
}
impl fmt::Display for WsUserTradesUpdateEventMessageMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TradeCancelConfirmed => "TRADE_CANCEL_CONFIRMED",
        };
        write!(f, "{}", s)
    }
}
