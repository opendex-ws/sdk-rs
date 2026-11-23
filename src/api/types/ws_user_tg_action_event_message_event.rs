pub use crate::prelude::*;

/// Event type. Always `USER_TG_ACTION`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUserTgActionEventMessageEvent {
    #[serde(rename = "USER_TG_ACTION")]
    UserTgAction,
}
impl fmt::Display for WsUserTgActionEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserTgAction => "USER_TG_ACTION",
        };
        write!(f, "{}", s)
    }
}
