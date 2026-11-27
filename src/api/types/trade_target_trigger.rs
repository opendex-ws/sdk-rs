pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum TradeTargetTrigger {
        #[serde(rename = "MULTIPLIER")]
        #[non_exhaustive]
        Multiplier {
            multiplier: Multiplier,
        },

        #[serde(rename = "PERCENT")]
        #[non_exhaustive]
        Percent {
            #[serde(rename = "changePct")]
            change_pct: ChangePercent,
        },

        #[serde(rename = "PRICE")]
        #[non_exhaustive]
        Price {
            #[serde(rename = "priceUsd")]
            price_usd: PositiveDecimalNumber,
        },

        #[serde(rename = "MARKET_CAP_USD")]
        #[non_exhaustive]
        MarketCapUsd {
            #[serde(rename = "marketCapUsd")]
            market_cap_usd: PositiveDecimalNumber,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl TradeTargetTrigger {
    pub fn multiplier(multiplier: Multiplier) -> Self {
        Self::Multiplier { multiplier }
    }

    pub fn percent(change_pct: ChangePercent) -> Self {
        Self::Percent { change_pct }
    }

    pub fn price(price_usd: PositiveDecimalNumber) -> Self {
        Self::Price { price_usd }
    }

    pub fn market_cap_usd(market_cap_usd: PositiveDecimalNumber) -> Self {
        Self::MarketCapUsd { market_cap_usd }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
