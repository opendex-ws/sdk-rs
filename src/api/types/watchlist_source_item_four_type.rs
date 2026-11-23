pub use crate::prelude::*;

/// Identifies this watchlist source as a wallet source. The value is always `WALLET`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WatchlistSourceItemFourType {
    #[serde(rename = "WALLET")]
    Wallet,
}
impl fmt::Display for WatchlistSourceItemFourType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Wallet => "WALLET",
        };
        write!(f, "{}", s)
    }
}
