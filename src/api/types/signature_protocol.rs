pub use crate::prelude::*;

/// Identifies the wallet-signature protocol used for Web3 authentication. Use `evm_personal_sign` for RH, and `solana_siws` or `solana_legacy` for SOL. Incompatible chain and protocol combinations are rejected.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SignatureProtocol {
    EvmPersonalSign,
    SolanaSiws,
    SolanaLegacy,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SignatureProtocol {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::EvmPersonalSign => serializer.serialize_str("evm_personal_sign"),
            Self::SolanaSiws => serializer.serialize_str("solana_siws"),
            Self::SolanaLegacy => serializer.serialize_str("solana_legacy"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SignatureProtocol {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "evm_personal_sign" => Ok(Self::EvmPersonalSign),
            "solana_siws" => Ok(Self::SolanaSiws),
            "solana_legacy" => Ok(Self::SolanaLegacy),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SignatureProtocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EvmPersonalSign => write!(f, "evm_personal_sign"),
            Self::SolanaSiws => write!(f, "solana_siws"),
            Self::SolanaLegacy => write!(f, "solana_legacy"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
