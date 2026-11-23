pub use crate::prelude::*;

/// Event type. Always `USER_TRADES_UPDATE`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUserTradesUpdateEventMessageEvent {
    #[serde(rename = "USER_TRADES_UPDATE")]
    UserTradesUpdate,
}
impl fmt::Display for WsUserTradesUpdateEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserTradesUpdate => "USER_TRADES_UPDATE",
        };
        write!(f, "{}", s)
    }
}
