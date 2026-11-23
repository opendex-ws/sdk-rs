pub use crate::prelude::*;

/// Identifies the settings-update operation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum SettingsUpdatedDetailAction {
    #[serde(rename = "UPDATE_SETTINGS")]
    UpdateSettings,
}
impl fmt::Display for SettingsUpdatedDetailAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UpdateSettings => "UPDATE_SETTINGS",
        };
        write!(f, "{}", s)
    }
}
