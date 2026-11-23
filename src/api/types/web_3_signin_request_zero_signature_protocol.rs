pub use crate::prelude::*;

/// Signature format used by this branch; it must be `solana_siws`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Web3SigninRequestZeroSignatureProtocol {
    #[serde(rename = "solana_siws")]
    SolanaSiws,
}
impl fmt::Display for Web3SigninRequestZeroSignatureProtocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::SolanaSiws => "solana_siws",
        };
        write!(f, "{}", s)
    }
}
