pub use crate::prelude::*;

/// Recommended swap fee, refreshed every five seconds from cached raw samples.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MarketOverviewResponseFeeEstimatesValue {
    #[serde(rename = "combinedFee")]
    pub combined_fee: MarketOverviewResponseFeeEstimatesValueCombinedFee,
    #[serde(rename = "priorityFee")]
    pub priority_fee: MarketOverviewResponseFeeEstimatesValuePriorityFee,
    /// Validator tip, also called a bribe. A valid zero is not missing data.
    #[serde(rename = "validatorTip")]
    pub validator_tip: MarketOverviewResponseFeeEstimatesValueValidatorTip,
}

impl MarketOverviewResponseFeeEstimatesValue {
    pub fn builder() -> MarketOverviewResponseFeeEstimatesValueBuilder {
        <MarketOverviewResponseFeeEstimatesValueBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketOverviewResponseFeeEstimatesValueBuilder {
    combined_fee: Option<MarketOverviewResponseFeeEstimatesValueCombinedFee>,
    priority_fee: Option<MarketOverviewResponseFeeEstimatesValuePriorityFee>,
    validator_tip: Option<MarketOverviewResponseFeeEstimatesValueValidatorTip>,
}

impl MarketOverviewResponseFeeEstimatesValueBuilder {
    pub fn combined_fee(
        mut self,
        value: MarketOverviewResponseFeeEstimatesValueCombinedFee,
    ) -> Self {
        self.combined_fee = Some(value);
        self
    }

    pub fn priority_fee(
        mut self,
        value: MarketOverviewResponseFeeEstimatesValuePriorityFee,
    ) -> Self {
        self.priority_fee = Some(value);
        self
    }

    pub fn validator_tip(
        mut self,
        value: MarketOverviewResponseFeeEstimatesValueValidatorTip,
    ) -> Self {
        self.validator_tip = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketOverviewResponseFeeEstimatesValue`].
    /// This method will fail if any of the following fields are not set:
    /// - [`combined_fee`](MarketOverviewResponseFeeEstimatesValueBuilder::combined_fee)
    /// - [`priority_fee`](MarketOverviewResponseFeeEstimatesValueBuilder::priority_fee)
    /// - [`validator_tip`](MarketOverviewResponseFeeEstimatesValueBuilder::validator_tip)
    pub fn build(self) -> Result<MarketOverviewResponseFeeEstimatesValue, BuildError> {
        Ok(MarketOverviewResponseFeeEstimatesValue {
            combined_fee: self
                .combined_fee
                .ok_or_else(|| BuildError::missing_field("combined_fee"))?,
            priority_fee: self
                .priority_fee
                .ok_or_else(|| BuildError::missing_field("priority_fee"))?,
            validator_tip: self
                .validator_tip
                .ok_or_else(|| BuildError::missing_field("validator_tip"))?,
        })
    }
}
