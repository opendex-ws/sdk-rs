pub use crate::prelude::*;

/// Set this value exactly to `trade:presets`. This authenticated topic delivers the authenticated user's trade preset updates.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeTradePresetsCommandTopic {
    #[serde(rename = "trade:presets")]
    TradePresets,
}
impl fmt::Display for WsSubscribeTradePresetsCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::TradePresets => "trade:presets",
        };
        write!(f, "{}", s)
    }
}
