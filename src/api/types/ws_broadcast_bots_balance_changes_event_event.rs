pub use crate::prelude::*;

/// Event discriminator for routing this frame. Always `BOTS_BALANCE_CHANGES`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastBotsBalanceChangesEventEvent {
    #[serde(rename = "BOTS_BALANCE_CHANGES")]
    BotsBalanceChanges,
}
impl fmt::Display for WsBroadcastBotsBalanceChangesEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BotsBalanceChanges => "BOTS_BALANCE_CHANGES",
        };
        write!(f, "{}", s)
    }
}
