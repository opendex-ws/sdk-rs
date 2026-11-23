pub use crate::prelude::*;

/// Always `USER_TRADE_UPDATE` for this user trade-update frame. Use `meta.tradeUpdate` (`TARGET_REMOVED`) to identify the target-removal lifecycle.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastTradeTargetRemovedUserTradeUpdateEventEvent {
    #[serde(rename = "USER_TRADE_UPDATE")]
    UserTradeUpdate,
}
impl fmt::Display for WsBroadcastTradeTargetRemovedUserTradeUpdateEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserTradeUpdate => "USER_TRADE_UPDATE",
        };
        write!(f, "{}", s)
    }
}
