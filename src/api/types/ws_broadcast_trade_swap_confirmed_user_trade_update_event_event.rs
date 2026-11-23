pub use crate::prelude::*;

/// Fixed event name for this frame: USER_TRADE_UPDATE.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeSwapConfirmedUserTradeUpdateEventEvent {
    #[serde(rename = "USER_TRADE_UPDATE")]
    UserTradeUpdate,
}
impl fmt::Display for WsBroadcastTradeSwapConfirmedUserTradeUpdateEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserTradeUpdate => "USER_TRADE_UPDATE",
        };
        write!(f, "{}", s)
    }
}
