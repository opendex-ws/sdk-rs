pub use crate::prelude::*;

/// Always `USER_TRADES_UPDATE` for this WebSocket broadcast frame.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeSwapFinalizedUserTradesUpdateEventEvent {
    #[serde(rename = "USER_TRADES_UPDATE")]
    UserTradesUpdate,
}
impl fmt::Display for WsBroadcastTradeSwapFinalizedUserTradesUpdateEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserTradesUpdate => "USER_TRADES_UPDATE",
        };
        write!(f, "{}", s)
    }
}
