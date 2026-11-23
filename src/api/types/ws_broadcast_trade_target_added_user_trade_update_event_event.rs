pub use crate::prelude::*;

/// Always `USER_TRADE_UPDATE`, identifying this frame as a user trade update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeTargetAddedUserTradeUpdateEventEvent {
    #[serde(rename = "USER_TRADE_UPDATE")]
    UserTradeUpdate,
}
impl fmt::Display for WsBroadcastTradeTargetAddedUserTradeUpdateEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserTradeUpdate => "USER_TRADE_UPDATE",
        };
        write!(f, "{}", s)
    }
}
