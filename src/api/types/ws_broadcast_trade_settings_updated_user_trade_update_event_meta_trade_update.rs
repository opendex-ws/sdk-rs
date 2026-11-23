pub use crate::prelude::*;

/// Lifecycle represented by this broadcast; always `SETTINGS_UPDATED` for a trade-settings update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventMetaTradeUpdate {
    #[serde(rename = "SETTINGS_UPDATED")]
    SettingsUpdated,
}
impl fmt::Display for WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SettingsUpdated => "SETTINGS_UPDATED",
        };
        write!(f, "{}", s)
    }
}
