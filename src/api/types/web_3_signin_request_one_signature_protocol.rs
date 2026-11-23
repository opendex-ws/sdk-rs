pub use crate::prelude::*;

/// Signature format used for this request: evm_personal_sign or solana_legacy.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Web3SigninRequestOneSignatureProtocol {
    EvmPersonalSign,
    SolanaLegacy,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for Web3SigninRequestOneSignatureProtocol {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::EvmPersonalSign => serializer.serialize_str("evm_personal_sign"),
            Self::SolanaLegacy => serializer.serialize_str("solana_legacy"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for Web3SigninRequestOneSignatureProtocol {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "evm_personal_sign" => Ok(Self::EvmPersonalSign),
            "solana_legacy" => Ok(Self::SolanaLegacy),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for Web3SigninRequestOneSignatureProtocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EvmPersonalSign => write!(f, "evm_personal_sign"),
            Self::SolanaLegacy => write!(f, "solana_legacy"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
