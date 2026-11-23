pub use crate::prelude::*;

/// Event type. Always `USER_TG_STATUS`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUserTgStatusEventMessageEvent {
    #[serde(rename = "USER_TG_STATUS")]
    UserTgStatus,
}
impl fmt::Display for WsUserTgStatusEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserTgStatus => "USER_TG_STATUS",
        };
        write!(f, "{}", s)
    }
}
