pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum CreateSellType {
    #[serde(rename = "FROM_TRADE")]
    #[non_exhaustive]
    FromTrade {
        #[serde(rename = "percentOfTrade")]
        #[serde(default)]
        percent_of_trade: StringEncodedDecimal,
        #[serde(rename = "tradeId")]
        #[serde(default)]
        trade_id: i64,
    },

    #[serde(rename = "FROM_WALLET")]
    #[non_exhaustive]
    FromWallet {
        #[serde(rename = "percentOfHoldings")]
        #[serde(default)]
        percent_of_holdings: StringEncodedDecimal,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl CreateSellType {
    pub fn from_trade(percent_of_trade: StringEncodedDecimal, trade_id: i64) -> Self {
        Self::FromTrade {
            percent_of_trade,
            trade_id,
        }
    }

    pub fn from_wallet(percent_of_holdings: StringEncodedDecimal) -> Self {
        Self::FromWallet {
            percent_of_holdings,
        }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
