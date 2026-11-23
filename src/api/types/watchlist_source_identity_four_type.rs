pub use crate::prelude::*;

/// Identifies this object as a wallet source; always `WALLET`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WatchlistSourceIdentityFourType {
    #[serde(rename = "WALLET")]
    Wallet,
}
impl fmt::Display for WatchlistSourceIdentityFourType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Wallet => "WALLET",
        };
        write!(f, "{}", s)
    }
}
