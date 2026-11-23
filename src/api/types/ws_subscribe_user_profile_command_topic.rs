pub use crate::prelude::*;

/// Subscribe to profile events for the authenticated user. Use the literal value `user:profile`; WebSocket authentication is required, and updates are delivered as `USER_PROFILE` events.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeUserProfileCommandTopic {
    #[serde(rename = "user:profile")]
    UserProfile,
}
impl fmt::Display for WsSubscribeUserProfileCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserProfile => "user:profile",
        };
        write!(f, "{}", s)
    }
}
