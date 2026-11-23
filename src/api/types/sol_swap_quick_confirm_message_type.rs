pub use crate::prelude::*;

/// Identifies a Solana swap quick-confirmation event. Its only valid value is `SWAP_QUICK_CONFIRM`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum SolSwapQuickConfirmMessageType {
    #[serde(rename = "SWAP_QUICK_CONFIRM")]
    SwapQuickConfirm,
}
impl fmt::Display for SolSwapQuickConfirmMessageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SwapQuickConfirm => "SWAP_QUICK_CONFIRM",
        };
        write!(f, "{}", s)
    }
}
