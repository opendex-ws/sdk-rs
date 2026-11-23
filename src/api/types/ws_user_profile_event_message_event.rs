pub use crate::prelude::*;

/// Event type. Always `USER_PROFILE`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUserProfileEventMessageEvent {
    #[serde(rename = "USER_PROFILE")]
    UserProfile,
}
impl fmt::Display for WsUserProfileEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserProfile => "USER_PROFILE",
        };
        write!(f, "{}", s)
    }
}
