pub use crate::prelude::*;

/// Event marker identifying this WebSocket metadata as a trade-update error; its value is always `TRADE_UPDATE_ERROR`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsErrorMetaTradeUpdate {
    #[serde(rename = "TRADE_UPDATE_ERROR")]
    TradeUpdateError,
}
impl fmt::Display for TradeWsErrorMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TradeUpdateError => "TRADE_UPDATE_ERROR",
        };
        write!(f, "{}", s)
    }
}
