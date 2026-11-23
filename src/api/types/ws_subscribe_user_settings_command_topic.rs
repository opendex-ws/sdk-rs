pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeUserSettingsCommandTopic {
    #[serde(rename = "user:settings")]
    UserSettings,
}
impl fmt::Display for WsSubscribeUserSettingsCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserSettings => "user:settings",
        };
        write!(f, "{}", s)
    }
}
