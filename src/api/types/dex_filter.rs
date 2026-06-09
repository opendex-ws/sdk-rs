pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DexFilter {
    UniswapV2,
    UniswapV3,
    Raydium,
    RaydiumCp,
    AerodromeV2,
    Pumpfun,
    Moonshot,
    MeteoraDyn,
    MeteoraDlmm,
    RaydiumClmm,
    Pumpswap,
    RaydiumLaunch,
    MeteoraBondingCurve,
    MeteoraDynV2,
    Heaven,
    FourmemeV2,
    LetsBonk,
    Believe,
    Bags,
    Printer,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for DexFilter {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::UniswapV2 => serializer.serialize_str("UNISWAP_V2"),
            Self::UniswapV3 => serializer.serialize_str("UNISWAP_V3"),
            Self::Raydium => serializer.serialize_str("RAYDIUM"),
            Self::RaydiumCp => serializer.serialize_str("RAYDIUM_CP"),
            Self::AerodromeV2 => serializer.serialize_str("AERODROME_V2"),
            Self::Pumpfun => serializer.serialize_str("PUMPFUN"),
            Self::Moonshot => serializer.serialize_str("MOONSHOT"),
            Self::MeteoraDyn => serializer.serialize_str("METEORA_DYN"),
            Self::MeteoraDlmm => serializer.serialize_str("METEORA_DLMM"),
            Self::RaydiumClmm => serializer.serialize_str("RAYDIUM_CLMM"),
            Self::Pumpswap => serializer.serialize_str("PUMPSWAP"),
            Self::RaydiumLaunch => serializer.serialize_str("RAYDIUM_LAUNCH"),
            Self::MeteoraBondingCurve => serializer.serialize_str("METEORA_BONDING_CURVE"),
            Self::MeteoraDynV2 => serializer.serialize_str("METEORA_DYN_V2"),
            Self::Heaven => serializer.serialize_str("HEAVEN"),
            Self::FourmemeV2 => serializer.serialize_str("FOURMEME_V2"),
            Self::LetsBonk => serializer.serialize_str("LETS_BONK"),
            Self::Believe => serializer.serialize_str("BELIEVE"),
            Self::Bags => serializer.serialize_str("BAGS"),
            Self::Printer => serializer.serialize_str("PRINTER"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for DexFilter {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "UNISWAP_V2" => Ok(Self::UniswapV2),
            "UNISWAP_V3" => Ok(Self::UniswapV3),
            "RAYDIUM" => Ok(Self::Raydium),
            "RAYDIUM_CP" => Ok(Self::RaydiumCp),
            "AERODROME_V2" => Ok(Self::AerodromeV2),
            "PUMPFUN" => Ok(Self::Pumpfun),
            "MOONSHOT" => Ok(Self::Moonshot),
            "METEORA_DYN" => Ok(Self::MeteoraDyn),
            "METEORA_DLMM" => Ok(Self::MeteoraDlmm),
            "RAYDIUM_CLMM" => Ok(Self::RaydiumClmm),
            "PUMPSWAP" => Ok(Self::Pumpswap),
            "RAYDIUM_LAUNCH" => Ok(Self::RaydiumLaunch),
            "METEORA_BONDING_CURVE" => Ok(Self::MeteoraBondingCurve),
            "METEORA_DYN_V2" => Ok(Self::MeteoraDynV2),
            "HEAVEN" => Ok(Self::Heaven),
            "FOURMEME_V2" => Ok(Self::FourmemeV2),
            "LETS_BONK" => Ok(Self::LetsBonk),
            "BELIEVE" => Ok(Self::Believe),
            "BAGS" => Ok(Self::Bags),
            "PRINTER" => Ok(Self::Printer),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for DexFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UniswapV2 => write!(f, "UNISWAP_V2"),
            Self::UniswapV3 => write!(f, "UNISWAP_V3"),
            Self::Raydium => write!(f, "RAYDIUM"),
            Self::RaydiumCp => write!(f, "RAYDIUM_CP"),
            Self::AerodromeV2 => write!(f, "AERODROME_V2"),
            Self::Pumpfun => write!(f, "PUMPFUN"),
            Self::Moonshot => write!(f, "MOONSHOT"),
            Self::MeteoraDyn => write!(f, "METEORA_DYN"),
            Self::MeteoraDlmm => write!(f, "METEORA_DLMM"),
            Self::RaydiumClmm => write!(f, "RAYDIUM_CLMM"),
            Self::Pumpswap => write!(f, "PUMPSWAP"),
            Self::RaydiumLaunch => write!(f, "RAYDIUM_LAUNCH"),
            Self::MeteoraBondingCurve => write!(f, "METEORA_BONDING_CURVE"),
            Self::MeteoraDynV2 => write!(f, "METEORA_DYN_V2"),
            Self::Heaven => write!(f, "HEAVEN"),
            Self::FourmemeV2 => write!(f, "FOURMEME_V2"),
            Self::LetsBonk => write!(f, "LETS_BONK"),
            Self::Believe => write!(f, "BELIEVE"),
            Self::Bags => write!(f, "BAGS"),
            Self::Printer => write!(f, "PRINTER"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
