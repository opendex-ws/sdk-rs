pub use crate::prelude::*;

/// Event type. Always `USER_TRADES`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUserTradesEventMessageEvent {
    #[serde(rename = "USER_TRADES")]
    UserTrades,
}
impl fmt::Display for WsUserTradesEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserTrades => "USER_TRADES",
        };
        write!(f, "{}", s)
    }
}
