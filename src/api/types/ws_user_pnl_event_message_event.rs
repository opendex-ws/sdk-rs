pub use crate::prelude::*;

/// Event type. Always `USER_PNL`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUserPnlEventMessageEvent {
    #[serde(rename = "USER_PNL")]
    UserPnl,
}
impl fmt::Display for WsUserPnlEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserPnl => "USER_PNL",
        };
        write!(f, "{}", s)
    }
}
