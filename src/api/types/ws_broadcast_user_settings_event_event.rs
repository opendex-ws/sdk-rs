pub use crate::prelude::*;

/// Event discriminator for a user-settings broadcast. Always `USER_SETTINGS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastUserSettingsEventEvent {
    #[serde(rename = "USER_SETTINGS")]
    UserSettings,
}
impl fmt::Display for WsBroadcastUserSettingsEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserSettings => "USER_SETTINGS",
        };
        write!(f, "{}", s)
    }
}
