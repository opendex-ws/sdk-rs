pub use crate::prelude::*;

/// Top-level event discriminator for a user-trades list update; always `USER_TRADES_UPDATE`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeTargetRemovedUserTradesUpdateEventEvent {
    #[serde(rename = "USER_TRADES_UPDATE")]
    UserTradesUpdate,
}
impl fmt::Display for WsBroadcastTradeTargetRemovedUserTradesUpdateEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserTradesUpdate => "USER_TRADES_UPDATE",
        };
        write!(f, "{}", s)
    }
}
