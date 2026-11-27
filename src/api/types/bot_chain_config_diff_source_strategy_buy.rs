pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum BotChainConfigDiffSourceStrategyBuy {
        #[serde(rename = "SOURCE_TRADE_PROPORTION")]
        #[non_exhaustive]
        SourceTradeProportion {
            proportion: Multiplier,
        },

        #[serde(rename = "WALLET_BALANCE_PERCENT")]
        #[non_exhaustive]
        WalletBalancePercent {
            pct: Percent,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl BotChainConfigDiffSourceStrategyBuy {
    pub fn source_trade_proportion(proportion: Multiplier) -> Self {
        Self::SourceTradeProportion { proportion }
    }

    pub fn wallet_balance_percent(pct: Percent) -> Self {
        Self::WalletBalancePercent { pct }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
