pub use crate::prelude::*;

/// Concrete Trading lifecycle represented by this broadcast frame.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsUserTradeUpdateEventMessageMetaTradeUpdate {
    #[serde(rename = "SWAP_QUICK_CONFIRM")]
    SwapQuickConfirm,
}
impl fmt::Display for WsUserTradeUpdateEventMessageMetaTradeUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SwapQuickConfirm => "SWAP_QUICK_CONFIRM",
        };
        write!(f, "{}", s)
    }
}
