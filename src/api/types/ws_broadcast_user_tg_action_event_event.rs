pub use crate::prelude::*;

/// Constant event name: `USER_TG_ACTION`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastUserTgActionEventEvent {
    #[serde(rename = "USER_TG_ACTION")]
    UserTgAction,
}
impl fmt::Display for WsBroadcastUserTgActionEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserTgAction => "USER_TG_ACTION",
        };
        write!(f, "{}", s)
    }
}
