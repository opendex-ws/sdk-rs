pub use crate::prelude::*;

/// Event type. Always `USER_TRADE_UPDATE_ERROR`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventEvent {
    #[serde(rename = "USER_TRADE_UPDATE_ERROR")]
    UserTradeUpdateError,
}
impl fmt::Display for WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserTradeUpdateError => "USER_TRADE_UPDATE_ERROR",
        };
        write!(f, "{}", s)
    }
}
