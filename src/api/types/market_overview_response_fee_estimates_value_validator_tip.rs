pub use crate::prelude::*;

/// Validator tip, also called a bribe. A valid zero is not missing data.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MarketOverviewResponseFeeEstimatesValueValidatorTip {
    /// Validator tip, also called a bribe. A valid zero is not missing data.
    ///
    /// Native/quote-token value.
    #[serde(with = "crate::core::number_serializers")]
    pub native: f64,
    /// Validator tip, also called a bribe. A valid zero is not missing data.
    ///
    /// Exact source or precomputed native/quote-token string. Division-derived values are precision-limited.
    #[serde(rename = "nativeStr")]
    pub native_str: String,
    /// Validator tip, also called a bribe. A valid zero is not missing data.
    ///
    /// USD value.
    #[serde(with = "crate::core::number_serializers")]
    pub usd: f64,
    /// Validator tip, also called a bribe. A valid zero is not missing data.
    ///
    /// Exact string representation of the USD value.
    #[serde(rename = "usdStr")]
    pub usd_str: String,
}

impl MarketOverviewResponseFeeEstimatesValueValidatorTip {
    pub fn builder() -> MarketOverviewResponseFeeEstimatesValueValidatorTipBuilder {
        <MarketOverviewResponseFeeEstimatesValueValidatorTipBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketOverviewResponseFeeEstimatesValueValidatorTipBuilder {
    native: Option<f64>,
    native_str: Option<String>,
    usd: Option<f64>,
    usd_str: Option<String>,
}

impl MarketOverviewResponseFeeEstimatesValueValidatorTipBuilder {
    pub fn native(mut self, value: f64) -> Self {
        self.native = Some(value);
        self
    }

    pub fn native_str(mut self, value: impl Into<String>) -> Self {
        self.native_str = Some(value.into());
        self
    }

    pub fn usd(mut self, value: f64) -> Self {
        self.usd = Some(value);
        self
    }

    pub fn usd_str(mut self, value: impl Into<String>) -> Self {
        self.usd_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MarketOverviewResponseFeeEstimatesValueValidatorTip`].
    /// This method will fail if any of the following fields are not set:
    /// - [`native`](MarketOverviewResponseFeeEstimatesValueValidatorTipBuilder::native)
    /// - [`native_str`](MarketOverviewResponseFeeEstimatesValueValidatorTipBuilder::native_str)
    /// - [`usd`](MarketOverviewResponseFeeEstimatesValueValidatorTipBuilder::usd)
    /// - [`usd_str`](MarketOverviewResponseFeeEstimatesValueValidatorTipBuilder::usd_str)
    pub fn build(self) -> Result<MarketOverviewResponseFeeEstimatesValueValidatorTip, BuildError> {
        Ok(MarketOverviewResponseFeeEstimatesValueValidatorTip {
            native: self
                .native
                .ok_or_else(|| BuildError::missing_field("native"))?,
            native_str: self
                .native_str
                .ok_or_else(|| BuildError::missing_field("native_str"))?,
            usd: self.usd.ok_or_else(|| BuildError::missing_field("usd"))?,
            usd_str: self
                .usd_str
                .ok_or_else(|| BuildError::missing_field("usd_str"))?,
        })
    }
}
