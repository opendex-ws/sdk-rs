pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MarketOverviewResponseFeeEstimatesValuePriorityFee {
    /// Native/quote-token value.
    #[serde(with = "crate::core::number_serializers")]
    pub native: f64,
    /// Exact source or precomputed native/quote-token string. Division-derived values are precision-limited.
    #[serde(rename = "nativeStr")]
    pub native_str: String,
    /// USD value.
    #[serde(with = "crate::core::number_serializers")]
    pub usd: f64,
    /// Exact string representation of the USD value.
    #[serde(rename = "usdStr")]
    pub usd_str: String,
}

impl MarketOverviewResponseFeeEstimatesValuePriorityFee {
    pub fn builder() -> MarketOverviewResponseFeeEstimatesValuePriorityFeeBuilder {
        <MarketOverviewResponseFeeEstimatesValuePriorityFeeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketOverviewResponseFeeEstimatesValuePriorityFeeBuilder {
    native: Option<f64>,
    native_str: Option<String>,
    usd: Option<f64>,
    usd_str: Option<String>,
}

impl MarketOverviewResponseFeeEstimatesValuePriorityFeeBuilder {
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

    /// Consumes the builder and constructs a [`MarketOverviewResponseFeeEstimatesValuePriorityFee`].
    /// This method will fail if any of the following fields are not set:
    /// - [`native`](MarketOverviewResponseFeeEstimatesValuePriorityFeeBuilder::native)
    /// - [`native_str`](MarketOverviewResponseFeeEstimatesValuePriorityFeeBuilder::native_str)
    /// - [`usd`](MarketOverviewResponseFeeEstimatesValuePriorityFeeBuilder::usd)
    /// - [`usd_str`](MarketOverviewResponseFeeEstimatesValuePriorityFeeBuilder::usd_str)
    pub fn build(self) -> Result<MarketOverviewResponseFeeEstimatesValuePriorityFee, BuildError> {
        Ok(MarketOverviewResponseFeeEstimatesValuePriorityFee {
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
