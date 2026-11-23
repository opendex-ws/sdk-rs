pub use crate::prelude::*;

/// Identifies this frame as a `USER_WITHDRAW` confirmed-withdraw event.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastUserWithdrawEventEvent {
    #[serde(rename = "USER_WITHDRAW")]
    UserWithdraw,
}
impl fmt::Display for WsBroadcastUserWithdrawEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserWithdraw => "USER_WITHDRAW",
        };
        write!(f, "{}", s)
    }
}
