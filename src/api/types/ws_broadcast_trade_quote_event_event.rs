pub use crate::prelude::*;

/// Event type. Always `TRADE_QUOTE`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeQuoteEventEvent {
    #[serde(rename = "TRADE_QUOTE")]
    TradeQuote,
}
impl fmt::Display for WsBroadcastTradeQuoteEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TradeQuote => "TRADE_QUOTE",
        };
        write!(f, "{}", s)
    }
}
