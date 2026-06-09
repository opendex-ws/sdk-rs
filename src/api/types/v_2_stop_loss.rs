pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "stopLossTargetType")]
#[non_exhaustive]
pub enum V2StopLoss {
    #[serde(rename = "MULTIPLE")]
    #[non_exhaustive]
    Multiple {
        #[serde(rename = "stopLossPercent")]
        #[serde(default)]
        stop_loss_percent: HumanPercent,
        #[serde(rename = "stopLossTrigger")]
        #[serde(default)]
        stop_loss_trigger: HumanMultiplier,
    },

    #[serde(rename = "PERCENTAGE")]
    #[non_exhaustive]
    Percentage {
        #[serde(rename = "stopLossPercent")]
        #[serde(default)]
        stop_loss_percent: HumanPercent,
        #[serde(rename = "stopLossSellAtPercent")]
        #[serde(default)]
        stop_loss_sell_at_percent: HumanPercent,
        #[serde(rename = "stopLossTrigger")]
        #[serde(default)]
        stop_loss_trigger: HumanMultiplier,
    },

    #[serde(rename = "PRICE")]
    #[non_exhaustive]
    Price {
        #[serde(rename = "stopLossPercent")]
        #[serde(default)]
        stop_loss_percent: HumanPercent,
        #[serde(rename = "stopLossSellAtUsd")]
        #[serde(default)]
        stop_loss_sell_at_usd: StringEncodedDecimal,
    },

    #[serde(rename = "MARKETCAP")]
    #[non_exhaustive]
    Marketcap {
        #[serde(rename = "stopLossPercent")]
        #[serde(default)]
        stop_loss_percent: HumanPercent,
        #[serde(rename = "stopLossSellAtMarketcap")]
        #[serde(default)]
        stop_loss_sell_at_marketcap: StringEncodedDecimal,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl V2StopLoss {
    pub fn multiple(stop_loss_percent: HumanPercent, stop_loss_trigger: HumanMultiplier) -> Self {
        Self::Multiple {
            stop_loss_percent,
            stop_loss_trigger,
        }
    }

    pub fn percentage(
        stop_loss_percent: HumanPercent,
        stop_loss_sell_at_percent: HumanPercent,
        stop_loss_trigger: HumanMultiplier,
    ) -> Self {
        Self::Percentage {
            stop_loss_percent,
            stop_loss_sell_at_percent,
            stop_loss_trigger,
        }
    }

    pub fn price(
        stop_loss_percent: HumanPercent,
        stop_loss_sell_at_usd: StringEncodedDecimal,
    ) -> Self {
        Self::Price {
            stop_loss_percent,
            stop_loss_sell_at_usd,
        }
    }

    pub fn marketcap(
        stop_loss_percent: HumanPercent,
        stop_loss_sell_at_marketcap: StringEncodedDecimal,
    ) -> Self {
        Self::Marketcap {
            stop_loss_percent,
            stop_loss_sell_at_marketcap,
        }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
