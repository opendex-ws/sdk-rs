pub use crate::prelude::*;

/// Subscription source to replace.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceTradePresetsCommandSource {
    #[serde(rename = "tradePresets")]
    TradePresets,
}
impl fmt::Display for WsUpdateSourceTradePresetsCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TradePresets => "tradePresets",
        };
        write!(f, "{}", s)
    }
}
