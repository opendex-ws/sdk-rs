pub use crate::prelude::*;

/// Event type. Always `BOTS_BALANCE_CHANGES`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBotsBalanceChangesEventMessageEvent {
    #[serde(rename = "BOTS_BALANCE_CHANGES")]
    BotsBalanceChanges,
}
impl fmt::Display for WsBotsBalanceChangesEventMessageEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BotsBalanceChanges => "BOTS_BALANCE_CHANGES",
        };
        write!(f, "{}", s)
    }
}
