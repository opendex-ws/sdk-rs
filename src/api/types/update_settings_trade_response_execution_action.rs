pub use crate::prelude::*;

/// Identifies this record as a trade-settings replacement. Its value is always UPDATE_SETTINGS.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum UpdateSettingsTradeResponseExecutionAction {
    #[serde(rename = "UPDATE_SETTINGS")]
    UpdateSettings,
}
impl fmt::Display for UpdateSettingsTradeResponseExecutionAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UpdateSettings => "UPDATE_SETTINGS",
        };
        write!(f, "{}", s)
    }
}
