pub use crate::prelude::*;

/// Identifies this as a wallet source; always `WALLET` in this variant.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WatchlistListTriggerSourceThreeType {
    #[serde(rename = "WALLET")]
    Wallet,
}
impl fmt::Display for WatchlistListTriggerSourceThreeType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Wallet => "WALLET",
        };
        write!(f, "{}", s)
    }
}
