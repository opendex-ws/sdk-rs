pub use crate::prelude::*;

/// Lifecycle represented by this broadcast frame; always `SETTINGS_UPDATED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventMetaTradeUpdate {
    #[serde(rename = "SETTINGS_UPDATED")]
    SettingsUpdated,
}
impl fmt::Display for WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SettingsUpdated => "SETTINGS_UPDATED",
        };
        write!(f, "{}", s)
    }
}
