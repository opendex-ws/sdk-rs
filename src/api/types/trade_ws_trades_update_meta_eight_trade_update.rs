pub use crate::prelude::*;

/// Identifies an update reporting that the affected trade's settings were updated. Its value is always `SETTINGS_UPDATED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsTradesUpdateMetaEightTradeUpdate {
    #[serde(rename = "SETTINGS_UPDATED")]
    SettingsUpdated,
}
impl fmt::Display for TradeWsTradesUpdateMetaEightTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SettingsUpdated => "SETTINGS_UPDATED",
        };
        write!(f, "{}", s)
    }
}
