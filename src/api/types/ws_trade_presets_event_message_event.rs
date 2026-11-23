pub use crate::prelude::*;

/// Event type. Always `TRADE_PRESETS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsTradePresetsEventMessageEvent {
    #[serde(rename = "TRADE_PRESETS")]
    TradePresets,
}
impl fmt::Display for WsTradePresetsEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TradePresets => "TRADE_PRESETS",
        };
        write!(f, "{}", s)
    }
}
