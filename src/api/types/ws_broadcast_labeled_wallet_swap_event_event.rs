pub use crate::prelude::*;

/// Event type. Always `LABELED_WALLET_SWAP`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WsBroadcastLabeledWalletSwapEventEvent {
    #[serde(rename = "LABELED_WALLET_SWAP")]
    LabeledWalletSwap,
}
impl fmt::Display for WsBroadcastLabeledWalletSwapEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::LabeledWalletSwap => "LABELED_WALLET_SWAP",
        };
        write!(f, "{}", s)
    }
}
