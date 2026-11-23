pub use crate::prelude::*;

/// Method used to sign in. `web3` uses a wallet signature; `partner_jwt` uses a partner-provided JWT.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SigninMethod {
    Web3,
    PartnerJwt,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SigninMethod {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Web3 => serializer.serialize_str("web3"),
            Self::PartnerJwt => serializer.serialize_str("partner_jwt"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SigninMethod {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "web3" => Ok(Self::Web3),
            "partner_jwt" => Ok(Self::PartnerJwt),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SigninMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Web3 => write!(f, "web3"),
            Self::PartnerJwt => write!(f, "partner_jwt"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
