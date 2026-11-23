pub use crate::prelude::*;

/// Who signs the withdrawal: `client` is the linked sign-in wallet, `server` is the server after validation, and `owner_proof` is the server after the owner signs the readable `ownerProof.message` (wallet) or gets a Google token with that nonce. For `owner_proof`, the confirmation sends `ownerProof` with the unchanged `transactionToSign`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WalletWithdrawSignatureModel {
    Client,
    Server,
    OwnerProof,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WalletWithdrawSignatureModel {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Client => serializer.serialize_str("client"),
            Self::Server => serializer.serialize_str("server"),
            Self::OwnerProof => serializer.serialize_str("owner_proof"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WalletWithdrawSignatureModel {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "client" => Ok(Self::Client),
            "server" => Ok(Self::Server),
            "owner_proof" => Ok(Self::OwnerProof),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WalletWithdrawSignatureModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Client => write!(f, "client"),
            Self::Server => write!(f, "server"),
            Self::OwnerProof => write!(f, "owner_proof"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
