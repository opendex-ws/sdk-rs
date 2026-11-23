pub use crate::prelude::*;

/// Top-level event name for this user trade update: always `USER_TRADE_UPDATE`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeSellSubmittedUserTradeUpdateEventEvent {
    #[serde(rename = "USER_TRADE_UPDATE")]
    UserTradeUpdate,
}
impl fmt::Display for WsBroadcastTradeSellSubmittedUserTradeUpdateEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserTradeUpdate => "USER_TRADE_UPDATE",
        };
        write!(f, "{}", s)
    }
}
