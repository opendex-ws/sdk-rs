pub use crate::prelude::*;

/// Fixed event name `USER_TG_STATUS` for Telegram session status broadcasts.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastUserTgStatusEventEvent {
    #[serde(rename = "USER_TG_STATUS")]
    UserTgStatus,
}
impl fmt::Display for WsBroadcastUserTgStatusEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserTgStatus => "USER_TG_STATUS",
        };
        write!(f, "{}", s)
    }
}
