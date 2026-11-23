pub use crate::prelude::*;

/// What part this transfer played in that activity.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WalletTransferEventTransferClass {
    DirectTransfer,
    SwapLeg,
    LiquidityLeg,
    StakeLeg,
    BridgeLeg,
    JitoTip,
    AccountFunding,
    ProgramTransfer,
    Unknown,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WalletTransferEventTransferClass {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::DirectTransfer => serializer.serialize_str("direct_transfer"),
            Self::SwapLeg => serializer.serialize_str("swap_leg"),
            Self::LiquidityLeg => serializer.serialize_str("liquidity_leg"),
            Self::StakeLeg => serializer.serialize_str("stake_leg"),
            Self::BridgeLeg => serializer.serialize_str("bridge_leg"),
            Self::JitoTip => serializer.serialize_str("jito_tip"),
            Self::AccountFunding => serializer.serialize_str("account_funding"),
            Self::ProgramTransfer => serializer.serialize_str("program_transfer"),
            Self::Unknown => serializer.serialize_str("unknown"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WalletTransferEventTransferClass {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "direct_transfer" => Ok(Self::DirectTransfer),
            "swap_leg" => Ok(Self::SwapLeg),
            "liquidity_leg" => Ok(Self::LiquidityLeg),
            "stake_leg" => Ok(Self::StakeLeg),
            "bridge_leg" => Ok(Self::BridgeLeg),
            "jito_tip" => Ok(Self::JitoTip),
            "account_funding" => Ok(Self::AccountFunding),
            "program_transfer" => Ok(Self::ProgramTransfer),
            "unknown" => Ok(Self::Unknown),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WalletTransferEventTransferClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DirectTransfer => write!(f, "direct_transfer"),
            Self::SwapLeg => write!(f, "swap_leg"),
            Self::LiquidityLeg => write!(f, "liquidity_leg"),
            Self::StakeLeg => write!(f, "stake_leg"),
            Self::BridgeLeg => write!(f, "bridge_leg"),
            Self::JitoTip => write!(f, "jito_tip"),
            Self::AccountFunding => write!(f, "account_funding"),
            Self::ProgramTransfer => write!(f, "program_transfer"),
            Self::Unknown => write!(f, "unknown"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
