pub use crate::prelude::*;

/// The fixed event name `USER_PROFILE`, identifying a frame that carries the authenticated user's profile snapshot.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastUserProfileEventEvent {
    #[serde(rename = "USER_PROFILE")]
    UserProfile,
}
impl fmt::Display for WsBroadcastUserProfileEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserProfile => "USER_PROFILE",
        };
        write!(f, "{}", s)
    }
}
