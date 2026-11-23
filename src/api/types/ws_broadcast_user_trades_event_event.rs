pub use crate::prelude::*;

/// Constant event discriminator for this frame; always `USER_TRADES`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastUserTradesEventEvent {
    #[serde(rename = "USER_TRADES")]
    UserTrades,
}
impl fmt::Display for WsBroadcastUserTradesEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserTrades => "USER_TRADES",
        };
        write!(f, "{}", s)
    }
}
