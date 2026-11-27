pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum PendingBuyStrategy {
        #[serde(rename = "MARKET")]
        #[non_exhaustive]
        Market {},

        #[serde(rename = "DIP")]
        #[non_exhaustive]
        Dip {
            #[serde(rename = "dipPct")]
            dip_pct: ChangePercent,
            trigger: PendingTradeSwapTrigger,
        },

        #[serde(rename = "LIMIT")]
        #[non_exhaustive]
        Limit {
            #[serde(rename = "priceUsd")]
            price_usd: PositiveDecimalNumber,
            trigger: PendingTradeSwapTrigger,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl PendingBuyStrategy {
    pub fn market() -> Self {
        Self::Market {}
    }

    pub fn dip(dip_pct: ChangePercent, trigger: PendingTradeSwapTrigger) -> Self {
        Self::Dip { dip_pct, trigger }
    }

    pub fn limit(price_usd: PositiveDecimalNumber, trigger: PendingTradeSwapTrigger) -> Self {
        Self::Limit { price_usd, trigger }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
