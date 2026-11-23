pub use crate::prelude::*;

/// Identifies this frame as a `USER_BALANCE` wallet balance event.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastUserBalanceEventEvent {
    #[serde(rename = "USER_BALANCE")]
    UserBalance,
}
impl fmt::Display for WsBroadcastUserBalanceEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserBalance => "USER_BALANCE",
        };
        write!(f, "{}", s)
    }
}
