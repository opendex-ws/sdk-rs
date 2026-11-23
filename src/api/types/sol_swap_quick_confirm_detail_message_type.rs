pub use crate::prelude::*;

/// Message discriminator for this detail object; always `SWAP_QUICK_CONFIRM`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum SolSwapQuickConfirmDetailMessageType {
    #[serde(rename = "SWAP_QUICK_CONFIRM")]
    SwapQuickConfirm,
}
impl fmt::Display for SolSwapQuickConfirmDetailMessageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SwapQuickConfirm => "SWAP_QUICK_CONFIRM",
        };
        write!(f, "{}", s)
    }
}
