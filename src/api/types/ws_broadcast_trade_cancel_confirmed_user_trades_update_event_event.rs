pub use crate::prelude::*;

/// Always `USER_TRADES_UPDATE`, identifying this frame as a user trade-list update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeCancelConfirmedUserTradesUpdateEventEvent {
    #[serde(rename = "USER_TRADES_UPDATE")]
    UserTradesUpdate,
}
impl fmt::Display for WsBroadcastTradeCancelConfirmedUserTradesUpdateEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserTradesUpdate => "USER_TRADES_UPDATE",
        };
        write!(f, "{}", s)
    }
}
