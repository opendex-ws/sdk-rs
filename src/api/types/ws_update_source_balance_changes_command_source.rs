pub use crate::prelude::*;

/// Identifies the page subscription source to replace.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUpdateSourceBalanceChangesCommandSource {
    #[serde(rename = "balanceChanges")]
    BalanceChanges,
}
impl fmt::Display for WsUpdateSourceBalanceChangesCommandSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::BalanceChanges => "balanceChanges",
        };
        write!(f, "{}", s)
    }
}
