pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "copyTradeAmountType")]
#[non_exhaustive]
pub enum V2CopyTradeAmountType {
    #[serde(rename = "FIXED")]
    #[non_exhaustive]
    Fixed { amount: SwapAmountType },

    #[serde(rename = "PROPORTION")]
    #[non_exhaustive]
    Proportion {
        #[serde(rename = "buyProportion")]
        #[serde(default)]
        buy_proportion: HumanPercent,
        #[serde(rename = "sellProportion")]
        #[serde(default)]
        sell_proportion: HumanPercent,
    },

    #[serde(rename = "PERCENTAGE")]
    #[non_exhaustive]
    Percentage {
        #[serde(rename = "buyPercentage")]
        #[serde(default)]
        buy_percentage: HumanPercent,
        #[serde(rename = "sellPercentage")]
        #[serde(default)]
        sell_percentage: HumanPercent,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl V2CopyTradeAmountType {
    pub fn fixed(amount: SwapAmountType) -> Self {
        Self::Fixed { amount }
    }

    pub fn proportion(buy_proportion: HumanPercent, sell_proportion: HumanPercent) -> Self {
        Self::Proportion {
            buy_proportion,
            sell_proportion,
        }
    }

    pub fn percentage(buy_percentage: HumanPercent, sell_percentage: HumanPercent) -> Self {
        Self::Percentage {
            buy_percentage,
            sell_percentage,
        }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
