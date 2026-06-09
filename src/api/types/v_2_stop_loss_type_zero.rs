pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct V2StopLossTypeZero {
    /// Percentage: `1.0` = 1%, `100.0` = 100%.
    #[serde(rename = "stopLossPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_loss_percent: Option<HumanPercent>,
    #[serde(rename = "stopLossTargetType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_loss_target_type: Option<V2StopLossTypeZeroStopLossTargetType>,
    /// Multiplier: trigger price as multiplier of entry. `0.5` = 0.5x.
    #[serde(rename = "stopLossTrigger")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_loss_trigger: Option<HumanMultiplier>,
    /// Percentage of tokens to sell: `10.0` = 10%, `50.0` = 50%.
    #[serde(rename = "stopLossSellAtPercent")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_loss_sell_at_percent: Option<HumanPercent>,
    #[serde(rename = "stopLossSellAtUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_loss_sell_at_usd: Option<StringEncodedDecimal>,
    #[serde(rename = "stopLossSellAtMarketcap")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_loss_sell_at_marketcap: Option<StringEncodedDecimal>,
    #[serde(rename = "stopLossType")]
    pub stop_loss_type: V2StopLossTypeZeroStopLossType,
}

impl V2StopLossTypeZero {
    pub fn builder() -> V2StopLossTypeZeroBuilder {
        <V2StopLossTypeZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct V2StopLossTypeZeroBuilder {
    stop_loss_percent: Option<HumanPercent>,
    stop_loss_target_type: Option<V2StopLossTypeZeroStopLossTargetType>,
    stop_loss_trigger: Option<HumanMultiplier>,
    stop_loss_sell_at_percent: Option<HumanPercent>,
    stop_loss_sell_at_usd: Option<StringEncodedDecimal>,
    stop_loss_sell_at_marketcap: Option<StringEncodedDecimal>,
    stop_loss_type: Option<V2StopLossTypeZeroStopLossType>,
}

impl V2StopLossTypeZeroBuilder {
    pub fn stop_loss_percent(mut self, value: HumanPercent) -> Self {
        self.stop_loss_percent = Some(value);
        self
    }

    pub fn stop_loss_target_type(mut self, value: V2StopLossTypeZeroStopLossTargetType) -> Self {
        self.stop_loss_target_type = Some(value);
        self
    }

    pub fn stop_loss_trigger(mut self, value: HumanMultiplier) -> Self {
        self.stop_loss_trigger = Some(value);
        self
    }

    pub fn stop_loss_sell_at_percent(mut self, value: HumanPercent) -> Self {
        self.stop_loss_sell_at_percent = Some(value);
        self
    }

    pub fn stop_loss_sell_at_usd(mut self, value: StringEncodedDecimal) -> Self {
        self.stop_loss_sell_at_usd = Some(value);
        self
    }

    pub fn stop_loss_sell_at_marketcap(mut self, value: StringEncodedDecimal) -> Self {
        self.stop_loss_sell_at_marketcap = Some(value);
        self
    }

    pub fn stop_loss_type(mut self, value: V2StopLossTypeZeroStopLossType) -> Self {
        self.stop_loss_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`V2StopLossTypeZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`stop_loss_type`](V2StopLossTypeZeroBuilder::stop_loss_type)
    pub fn build(self) -> Result<V2StopLossTypeZero, BuildError> {
        Ok(V2StopLossTypeZero {
            stop_loss_percent: self.stop_loss_percent,
            stop_loss_target_type: self.stop_loss_target_type,
            stop_loss_trigger: self.stop_loss_trigger,
            stop_loss_sell_at_percent: self.stop_loss_sell_at_percent,
            stop_loss_sell_at_usd: self.stop_loss_sell_at_usd,
            stop_loss_sell_at_marketcap: self.stop_loss_sell_at_marketcap,
            stop_loss_type: self
                .stop_loss_type
                .ok_or_else(|| BuildError::missing_field("stop_loss_type"))?,
        })
    }
}
