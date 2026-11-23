pub use crate::prelude::*;

/// Market capitalization implied by `avgEntryPrice`. Both values are 0 before any buy confirms.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TradeBaseAvgEntryMcap {
    /// Average entry market capitalization in the chain's native currency.
    #[serde(with = "crate::core::number_serializers")]
    pub native: f64,
    /// Exact decimal string representation of `avgEntryMcap.native` in the chain's native currency.
    #[serde(rename = "nativeStr")]
    pub native_str: String,
    /// Average entry market capitalization in US dollars.
    #[serde(with = "crate::core::number_serializers")]
    pub usd: f64,
    /// Exact decimal string representation of `avgEntryMcap.usd` in US dollars.
    #[serde(rename = "usdStr")]
    pub usd_str: String,
}

impl TradeBaseAvgEntryMcap {
    pub fn builder() -> TradeBaseAvgEntryMcapBuilder {
        <TradeBaseAvgEntryMcapBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeBaseAvgEntryMcapBuilder {
    native: Option<f64>,
    native_str: Option<String>,
    usd: Option<f64>,
    usd_str: Option<String>,
}

impl TradeBaseAvgEntryMcapBuilder {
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

    /// Consumes the builder and constructs a [`TradeBaseAvgEntryMcap`].
    /// This method will fail if any of the following fields are not set:
    /// - [`native`](TradeBaseAvgEntryMcapBuilder::native)
    /// - [`native_str`](TradeBaseAvgEntryMcapBuilder::native_str)
    /// - [`usd`](TradeBaseAvgEntryMcapBuilder::usd)
    /// - [`usd_str`](TradeBaseAvgEntryMcapBuilder::usd_str)
    pub fn build(self) -> Result<TradeBaseAvgEntryMcap, BuildError> {
        Ok(TradeBaseAvgEntryMcap {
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
