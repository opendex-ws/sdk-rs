pub use crate::prelude::*;

/// Event type. Always `USER_DEPOSIT`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUserDepositEventMessageEvent {
    #[serde(rename = "USER_DEPOSIT")]
    UserDeposit,
}
impl fmt::Display for WsUserDepositEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserDeposit => "USER_DEPOSIT",
        };
        write!(f, "{}", s)
    }
}
