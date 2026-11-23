pub use crate::prelude::*;

/// Metric used to order scanner results. Accepted values are `price5M`, `price1H`, `price6H`, `price24H`, `volume`, `txns`, `buys`, `sells`, `trending`, `age`, `liquidity`, `mcap`, and `migration`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RankBy {
    Price5M,
    Price1H,
    Price6H,
    Price24H,
    Volume,
    Txns,
    Buys,
    Sells,
    Trending,
    Age,
    Liquidity,
    Mcap,
    Migration,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for RankBy {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Price5M => serializer.serialize_str("price5M"),
            Self::Price1H => serializer.serialize_str("price1H"),
            Self::Price6H => serializer.serialize_str("price6H"),
            Self::Price24H => serializer.serialize_str("price24H"),
            Self::Volume => serializer.serialize_str("volume"),
            Self::Txns => serializer.serialize_str("txns"),
            Self::Buys => serializer.serialize_str("buys"),
            Self::Sells => serializer.serialize_str("sells"),
            Self::Trending => serializer.serialize_str("trending"),
            Self::Age => serializer.serialize_str("age"),
            Self::Liquidity => serializer.serialize_str("liquidity"),
            Self::Mcap => serializer.serialize_str("mcap"),
            Self::Migration => serializer.serialize_str("migration"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for RankBy {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "price5M" => Ok(Self::Price5M),
            "price1H" => Ok(Self::Price1H),
            "price6H" => Ok(Self::Price6H),
            "price24H" => Ok(Self::Price24H),
            "volume" => Ok(Self::Volume),
            "txns" => Ok(Self::Txns),
            "buys" => Ok(Self::Buys),
            "sells" => Ok(Self::Sells),
            "trending" => Ok(Self::Trending),
            "age" => Ok(Self::Age),
            "liquidity" => Ok(Self::Liquidity),
            "mcap" => Ok(Self::Mcap),
            "migration" => Ok(Self::Migration),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for RankBy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Price5M => write!(f, "price5M"),
            Self::Price1H => write!(f, "price1H"),
            Self::Price6H => write!(f, "price6H"),
            Self::Price24H => write!(f, "price24H"),
            Self::Volume => write!(f, "volume"),
            Self::Txns => write!(f, "txns"),
            Self::Buys => write!(f, "buys"),
            Self::Sells => write!(f, "sells"),
            Self::Trending => write!(f, "trending"),
            Self::Age => write!(f, "age"),
            Self::Liquidity => write!(f, "liquidity"),
            Self::Mcap => write!(f, "mcap"),
            Self::Migration => write!(f, "migration"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
