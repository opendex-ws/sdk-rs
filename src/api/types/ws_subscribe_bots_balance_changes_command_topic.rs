pub use crate::prelude::*;

/// Subscription topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsSubscribeBotsBalanceChangesCommandTopic {
    #[serde(rename = "bots:balance-changes")]
    BotsBalanceChanges,
}
impl fmt::Display for WsSubscribeBotsBalanceChangesCommandTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BotsBalanceChanges => "bots:balance-changes",
        };
        write!(f, "{}", s)
    }
}
