pub use crate::prelude::*;

/// Private live user P&L snapshot.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastUserPnlEventTopic {
    #[serde(rename = "USER_PNL")]
    UserPnl,
}
impl fmt::Display for WsBroadcastUserPnlEventTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserPnl => "USER_PNL",
        };
        write!(f, "{}", s)
    }
}
