pub use crate::prelude::*;

/// Event type. Always `USER_BALANCE`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUserBalanceEventMessageEvent {
    #[serde(rename = "USER_BALANCE")]
    UserBalance,
}
impl fmt::Display for WsUserBalanceEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserBalance => "USER_BALANCE",
        };
        write!(f, "{}", s)
    }
}
