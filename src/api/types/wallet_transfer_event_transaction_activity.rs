pub use crate::prelude::*;

/// What the surrounding transaction was doing, such as a swap or a stake.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WalletTransferEventTransactionActivity {
    Transfer,
    Swap,
    Liquidity,
    Stake,
    Bridge,
    ProgramInteraction,
    Unknown,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WalletTransferEventTransactionActivity {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Transfer => serializer.serialize_str("transfer"),
            Self::Swap => serializer.serialize_str("swap"),
            Self::Liquidity => serializer.serialize_str("liquidity"),
            Self::Stake => serializer.serialize_str("stake"),
            Self::Bridge => serializer.serialize_str("bridge"),
            Self::ProgramInteraction => serializer.serialize_str("program_interaction"),
            Self::Unknown => serializer.serialize_str("unknown"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WalletTransferEventTransactionActivity {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "transfer" => Ok(Self::Transfer),
            "swap" => Ok(Self::Swap),
            "liquidity" => Ok(Self::Liquidity),
            "stake" => Ok(Self::Stake),
            "bridge" => Ok(Self::Bridge),
            "program_interaction" => Ok(Self::ProgramInteraction),
            "unknown" => Ok(Self::Unknown),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WalletTransferEventTransactionActivity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Transfer => write!(f, "transfer"),
            Self::Swap => write!(f, "swap"),
            Self::Liquidity => write!(f, "liquidity"),
            Self::Stake => write!(f, "stake"),
            Self::Bridge => write!(f, "bridge"),
            Self::ProgramInteraction => write!(f, "program_interaction"),
            Self::Unknown => write!(f, "unknown"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
