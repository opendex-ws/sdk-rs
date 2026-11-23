pub use crate::prelude::*;

/// Event type. Always `USER_SETTINGS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUserSettingsEventMessageEvent {
    #[serde(rename = "USER_SETTINGS")]
    UserSettings,
}
impl fmt::Display for WsUserSettingsEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserSettings => "USER_SETTINGS",
        };
        write!(f, "{}", s)
    }
}
