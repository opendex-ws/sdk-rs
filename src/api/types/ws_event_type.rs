pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WsEventType {
    PegPrices,
    TokenCandle,
    TokenPrice,
    TokenStats,
    TokenSwaps,
    TokenHolderCount,
    TokenHolderBalances,
    TokenHoldersTop10,
    TokenHoldersChange,
    TokenTopTraders,
    TokenMigration,
    UserTradeUpdate,
    UserTradeUpdateError,
    UserSolSwapQuickConfirm,
    Builtin,
    Telegram,
    CopyTrade,
    UserList,
    UserBalance,
    UserTradesUpdate,
    UserTgQrLogin,
    UserTgAction,
    ScannerTokens,
    ScannerUpdate,
    ScannerNewToken,
    ScannerRemove,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WsEventType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::PegPrices => serializer.serialize_str("PEG_PRICES"),
            Self::TokenCandle => serializer.serialize_str("TOKEN_CANDLE"),
            Self::TokenPrice => serializer.serialize_str("TOKEN_PRICE"),
            Self::TokenStats => serializer.serialize_str("TOKEN_STATS"),
            Self::TokenSwaps => serializer.serialize_str("TOKEN_SWAPS"),
            Self::TokenHolderCount => serializer.serialize_str("TOKEN_HOLDER_COUNT"),
            Self::TokenHolderBalances => serializer.serialize_str("TOKEN_HOLDER_BALANCES"),
            Self::TokenHoldersTop10 => serializer.serialize_str("TOKEN_HOLDERS_TOP10"),
            Self::TokenHoldersChange => serializer.serialize_str("TOKEN_HOLDERS_CHANGE"),
            Self::TokenTopTraders => serializer.serialize_str("TOKEN_TOP_TRADERS"),
            Self::TokenMigration => serializer.serialize_str("TOKEN_MIGRATION"),
            Self::UserTradeUpdate => serializer.serialize_str("USER_TRADE_UPDATE"),
            Self::UserTradeUpdateError => serializer.serialize_str("USER_TRADE_UPDATE_ERROR"),
            Self::UserSolSwapQuickConfirm => {
                serializer.serialize_str("USER_SOL_SWAP_QUICK_CONFIRM")
            }
            Self::Builtin => serializer.serialize_str("BUILTIN"),
            Self::Telegram => serializer.serialize_str("TELEGRAM"),
            Self::CopyTrade => serializer.serialize_str("COPY_TRADE"),
            Self::UserList => serializer.serialize_str("USER_LIST"),
            Self::UserBalance => serializer.serialize_str("USER_BALANCE"),
            Self::UserTradesUpdate => serializer.serialize_str("USER_TRADES_UPDATE"),
            Self::UserTgQrLogin => serializer.serialize_str("USER_TG_QR_LOGIN"),
            Self::UserTgAction => serializer.serialize_str("USER_TG_ACTION"),
            Self::ScannerTokens => serializer.serialize_str("SCANNER_TOKENS"),
            Self::ScannerUpdate => serializer.serialize_str("SCANNER_UPDATE"),
            Self::ScannerNewToken => serializer.serialize_str("SCANNER_NEW_TOKEN"),
            Self::ScannerRemove => serializer.serialize_str("SCANNER_REMOVE"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WsEventType {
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
            "TOKEN_HOLDERS_TOP10" => Ok(Self::TokenHoldersTop10),
            "TOKEN_HOLDERS_CHANGE" => Ok(Self::TokenHoldersChange),
            "TOKEN_TOP_TRADERS" => Ok(Self::TokenTopTraders),
            "TOKEN_MIGRATION" => Ok(Self::TokenMigration),
            "USER_TRADE_UPDATE" => Ok(Self::UserTradeUpdate),
            "USER_TRADE_UPDATE_ERROR" => Ok(Self::UserTradeUpdateError),
            "USER_SOL_SWAP_QUICK_CONFIRM" => Ok(Self::UserSolSwapQuickConfirm),
            "BUILTIN" => Ok(Self::Builtin),
            "TELEGRAM" => Ok(Self::Telegram),
            "COPY_TRADE" => Ok(Self::CopyTrade),
            "USER_LIST" => Ok(Self::UserList),
            "USER_BALANCE" => Ok(Self::UserBalance),
            "USER_TRADES_UPDATE" => Ok(Self::UserTradesUpdate),
            "USER_TG_QR_LOGIN" => Ok(Self::UserTgQrLogin),
            "USER_TG_ACTION" => Ok(Self::UserTgAction),
            "SCANNER_TOKENS" => Ok(Self::ScannerTokens),
            "SCANNER_UPDATE" => Ok(Self::ScannerUpdate),
            "SCANNER_NEW_TOKEN" => Ok(Self::ScannerNewToken),
            "SCANNER_REMOVE" => Ok(Self::ScannerRemove),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WsEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PegPrices => write!(f, "PEG_PRICES"),
            Self::TokenCandle => write!(f, "TOKEN_CANDLE"),
            Self::TokenPrice => write!(f, "TOKEN_PRICE"),
            Self::TokenStats => write!(f, "TOKEN_STATS"),
            Self::TokenSwaps => write!(f, "TOKEN_SWAPS"),
            Self::TokenHolderCount => write!(f, "TOKEN_HOLDER_COUNT"),
            Self::TokenHolderBalances => write!(f, "TOKEN_HOLDER_BALANCES"),
            Self::TokenHoldersTop10 => write!(f, "TOKEN_HOLDERS_TOP10"),
            Self::TokenHoldersChange => write!(f, "TOKEN_HOLDERS_CHANGE"),
            Self::TokenTopTraders => write!(f, "TOKEN_TOP_TRADERS"),
            Self::TokenMigration => write!(f, "TOKEN_MIGRATION"),
            Self::UserTradeUpdate => write!(f, "USER_TRADE_UPDATE"),
            Self::UserTradeUpdateError => write!(f, "USER_TRADE_UPDATE_ERROR"),
            Self::UserSolSwapQuickConfirm => write!(f, "USER_SOL_SWAP_QUICK_CONFIRM"),
            Self::Builtin => write!(f, "BUILTIN"),
            Self::Telegram => write!(f, "TELEGRAM"),
            Self::CopyTrade => write!(f, "COPY_TRADE"),
            Self::UserList => write!(f, "USER_LIST"),
            Self::UserBalance => write!(f, "USER_BALANCE"),
            Self::UserTradesUpdate => write!(f, "USER_TRADES_UPDATE"),
            Self::UserTgQrLogin => write!(f, "USER_TG_QR_LOGIN"),
            Self::UserTgAction => write!(f, "USER_TG_ACTION"),
            Self::ScannerTokens => write!(f, "SCANNER_TOKENS"),
            Self::ScannerUpdate => write!(f, "SCANNER_UPDATE"),
            Self::ScannerNewToken => write!(f, "SCANNER_NEW_TOKEN"),
            Self::ScannerRemove => write!(f, "SCANNER_REMOVE"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
