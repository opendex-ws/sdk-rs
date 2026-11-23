pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PendingTradeSwapTriggerValueMarketCap {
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

impl PendingTradeSwapTriggerValueMarketCap {
    pub fn builder() -> PendingTradeSwapTriggerValueMarketCapBuilder {
        <PendingTradeSwapTriggerValueMarketCapBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PendingTradeSwapTriggerValueMarketCapBuilder {
    native: Option<f64>,
    native_str: Option<String>,
    usd: Option<f64>,
    usd_str: Option<String>,
}

impl PendingTradeSwapTriggerValueMarketCapBuilder {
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

    /// Consumes the builder and constructs a [`PendingTradeSwapTriggerValueMarketCap`].
    /// This method will fail if any of the following fields are not set:
    /// - [`native`](PendingTradeSwapTriggerValueMarketCapBuilder::native)
    /// - [`native_str`](PendingTradeSwapTriggerValueMarketCapBuilder::native_str)
    /// - [`usd`](PendingTradeSwapTriggerValueMarketCapBuilder::usd)
    /// - [`usd_str`](PendingTradeSwapTriggerValueMarketCapBuilder::usd_str)
    pub fn build(self) -> Result<PendingTradeSwapTriggerValueMarketCap, BuildError> {
        Ok(PendingTradeSwapTriggerValueMarketCap {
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
