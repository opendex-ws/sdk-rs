pub use crate::prelude::*;

/// Concrete Trading lifecycle represented by this broadcast frame.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUserTradeUpdateErrorEventMessageMetaTradeUpdate {
    #[serde(rename = "TRADE_UPDATE_ERROR")]
    TradeUpdateError,
}
impl fmt::Display for WsUserTradeUpdateErrorEventMessageMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TradeUpdateError => "TRADE_UPDATE_ERROR",
        };
        write!(f, "{}", s)
    }
}
