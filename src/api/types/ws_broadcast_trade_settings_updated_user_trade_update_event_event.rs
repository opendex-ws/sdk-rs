pub use crate::prelude::*;

/// Event type. Always `USER_TRADE_UPDATE`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventEvent {
    #[serde(rename = "USER_TRADE_UPDATE")]
    UserTradeUpdate,
}
impl fmt::Display for WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserTradeUpdate => "USER_TRADE_UPDATE",
        };
        write!(f, "{}", s)
    }
}
