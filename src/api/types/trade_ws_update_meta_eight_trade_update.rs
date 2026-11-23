pub use crate::prelude::*;

/// The fixed value `SETTINGS_UPDATED` identifies an update reporting that trade settings were updated.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TradeWsUpdateMetaEightTradeUpdate {
    #[serde(rename = "SETTINGS_UPDATED")]
    SettingsUpdated,
}
impl fmt::Display for TradeWsUpdateMetaEightTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SettingsUpdated => "SETTINGS_UPDATED",
        };
        write!(f, "{}", s)
    }
}
