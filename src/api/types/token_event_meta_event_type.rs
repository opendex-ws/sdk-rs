pub use crate::prelude::*;

/// WebSocket event category associated with this metadata. Accepted values are PEG_PRICES, TOKEN_CANDLE, TOKEN_PRICE, TOKEN_STATS, TOKEN_SWAPS, TOKEN_HOLDER_COUNT, TOKEN_HOLDER_BALANCES, TOKEN_HOLDERS_CHANGE, TOKEN_TOP_TRADERS, TOKEN_MIGRATION, SCANNER_TOKENS, and SCANNER_UPDATE.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TokenEventMetaEventType {
    PegPrices,
    TokenCandle,
    TokenPrice,
    TokenStats,
    TokenSwaps,
    TokenHolderCount,
    TokenHolderBalances,
    TokenHoldersChange,
    TokenTopTraders,
    TokenMigration,
    ScannerTokens,
    ScannerUpdate,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TokenEventMetaEventType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::PegPrices => serializer.serialize_str("PEG_PRICES"),
            Self::TokenCandle => serializer.serialize_str("TOKEN_CANDLE"),
            Self::TokenPrice => serializer.serialize_str("TOKEN_PRICE"),
            Self::TokenStats => serializer.serialize_str("TOKEN_STATS"),
            Self::TokenSwaps => serializer.serialize_str("TOKEN_SWAPS"),
            Self::TokenHolderCount => serializer.serialize_str("TOKEN_HOLDER_COUNT"),
            Self::TokenHolderBalances => serializer.serialize_str("TOKEN_HOLDER_BALANCES"),
            Self::TokenHoldersChange => serializer.serialize_str("TOKEN_HOLDERS_CHANGE"),
            Self::TokenTopTraders => serializer.serialize_str("TOKEN_TOP_TRADERS"),
            Self::TokenMigration => serializer.serialize_str("TOKEN_MIGRATION"),
            Self::ScannerTokens => serializer.serialize_str("SCANNER_TOKENS"),
            Self::ScannerUpdate => serializer.serialize_str("SCANNER_UPDATE"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TokenEventMetaEventType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "PEG_PRICES" => Ok(Self::PegPrices),
            "TOKEN_CANDLE" => Ok(Self::TokenCandle),
            "TOKEN_PRICE" => Ok(Self::TokenPrice),
            "TOKEN_STATS" => Ok(Self::TokenStats),
            "TOKEN_SWAPS" => Ok(Self::TokenSwaps),
            "TOKEN_HOLDER_COUNT" => Ok(Self::TokenHolderCount),
            "TOKEN_HOLDER_BALANCES" => Ok(Self::TokenHolderBalances),
            "TOKEN_HOLDERS_CHANGE" => Ok(Self::TokenHoldersChange),
            "TOKEN_TOP_TRADERS" => Ok(Self::TokenTopTraders),
            "TOKEN_MIGRATION" => Ok(Self::TokenMigration),
            "SCANNER_TOKENS" => Ok(Self::ScannerTokens),
            "SCANNER_UPDATE" => Ok(Self::ScannerUpdate),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TokenEventMetaEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PegPrices => write!(f, "PEG_PRICES"),
            Self::TokenCandle => write!(f, "TOKEN_CANDLE"),
            Self::TokenPrice => write!(f, "TOKEN_PRICE"),
            Self::TokenStats => write!(f, "TOKEN_STATS"),
            Self::TokenSwaps => write!(f, "TOKEN_SWAPS"),
            Self::TokenHolderCount => write!(f, "TOKEN_HOLDER_COUNT"),
            Self::TokenHolderBalances => write!(f, "TOKEN_HOLDER_BALANCES"),
            Self::TokenHoldersChange => write!(f, "TOKEN_HOLDERS_CHANGE"),
            Self::TokenTopTraders => write!(f, "TOKEN_TOP_TRADERS"),
            Self::TokenMigration => write!(f, "TOKEN_MIGRATION"),
            Self::ScannerTokens => write!(f, "SCANNER_TOKENS"),
            Self::ScannerUpdate => write!(f, "SCANNER_UPDATE"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
