pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "sellTargetType")]
#[non_exhaustive]
pub enum V2SellTargetType {
    #[serde(rename = "MULTIPLE")]
    #[non_exhaustive]
    Multiple {
        #[serde(default)]
        multiple: HumanMultiplier,
        #[serde(default)]
        percentage: HumanPercent,
    },

    #[serde(rename = "PERCENTAGE")]
    #[non_exhaustive]
    Percentage {
        #[serde(default)]
        multiple: HumanMultiplier,
        #[serde(default)]
        percentage: HumanPercent,
        #[serde(rename = "sellAtPercent")]
        #[serde(default)]
        sell_at_percent: HumanDeciPercent,
    },

    #[serde(rename = "MARKETCAP")]
    #[non_exhaustive]
    Marketcap {
        #[serde(default)]
        percentage: HumanPercent,
        #[serde(rename = "sellAtMarketcap")]
        #[serde(default)]
        sell_at_marketcap: StringEncodedDecimal,
    },

    #[serde(rename = "USD")]
    #[non_exhaustive]
    Usd {
        #[serde(default)]
        percentage: HumanPercent,
        #[serde(rename = "sellAtUsd")]
        #[serde(default)]
        sell_at_usd: StringEncodedDecimal,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl V2SellTargetType {
    pub fn multiple(multiple: HumanMultiplier, percentage: HumanPercent) -> Self {
        Self::Multiple {
            multiple,
            percentage,
        }
    }

    pub fn percentage(
        multiple: HumanMultiplier,
        percentage: HumanPercent,
        sell_at_percent: HumanDeciPercent,
    ) -> Self {
        Self::Percentage {
            multiple,
            percentage,
            sell_at_percent,
        }
    }

    pub fn marketcap(percentage: HumanPercent, sell_at_marketcap: StringEncodedDecimal) -> Self {
        Self::Marketcap {
            percentage,
            sell_at_marketcap,
        }
    }

    pub fn usd(percentage: HumanPercent, sell_at_usd: StringEncodedDecimal) -> Self {
        Self::Usd {
            percentage,
            sell_at_usd,
        }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
