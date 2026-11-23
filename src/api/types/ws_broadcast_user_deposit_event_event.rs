pub use crate::prelude::*;

/// Identifies this frame as a `USER_DEPOSIT` confirmed-deposit event.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastUserDepositEventEvent {
    #[serde(rename = "USER_DEPOSIT")]
    UserDeposit,
}
impl fmt::Display for WsBroadcastUserDepositEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserDeposit => "USER_DEPOSIT",
        };
        write!(f, "{}", s)
    }
}
