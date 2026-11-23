pub use crate::prelude::*;

/// Event type. Always `USER_WITHDRAW`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUserWithdrawEventMessageEvent {
    #[serde(rename = "USER_WITHDRAW")]
    UserWithdraw,
}
impl fmt::Display for WsUserWithdrawEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserWithdraw => "USER_WITHDRAW",
        };
        write!(f, "{}", s)
    }
}
