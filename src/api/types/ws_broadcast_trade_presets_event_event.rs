pub use crate::prelude::*;

/// Identifies this frame as a trade-presets update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradePresetsEventEvent {
    #[serde(rename = "TRADE_PRESETS")]
    TradePresets,
}
impl fmt::Display for WsBroadcastTradePresetsEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TradePresets => "TRADE_PRESETS",
        };
        write!(f, "{}", s)
    }
}
