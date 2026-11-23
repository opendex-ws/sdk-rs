pub use crate::prelude::*;

/// Market capitalization implied by `avgClosingPrice`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CompletedTradeAvgClosingMcap {
    /// Average closing market capitalization in the chain’s native or quote-token denomination.
    #[serde(with = "crate::core::number_serializers")]
    pub native: f64,
    /// Exact decimal text for the average closing market capitalization in the chain’s native or quote-token denomination.
    #[serde(rename = "nativeStr")]
    pub native_str: String,
    /// Average closing market capitalization in US dollars.
    #[serde(with = "crate::core::number_serializers")]
    pub usd: f64,
    /// Exact decimal text for the average closing market capitalization in US dollars.
    #[serde(rename = "usdStr")]
    pub usd_str: String,
}

impl CompletedTradeAvgClosingMcap {
    pub fn builder() -> CompletedTradeAvgClosingMcapBuilder {
        <CompletedTradeAvgClosingMcapBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CompletedTradeAvgClosingMcapBuilder {
    native: Option<f64>,
    native_str: Option<String>,
    usd: Option<f64>,
    usd_str: Option<String>,
}

impl CompletedTradeAvgClosingMcapBuilder {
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

    /// Consumes the builder and constructs a [`CompletedTradeAvgClosingMcap`].
    /// This method will fail if any of the following fields are not set:
    /// - [`native`](CompletedTradeAvgClosingMcapBuilder::native)
    /// - [`native_str`](CompletedTradeAvgClosingMcapBuilder::native_str)
    /// - [`usd`](CompletedTradeAvgClosingMcapBuilder::usd)
    /// - [`usd_str`](CompletedTradeAvgClosingMcapBuilder::usd_str)
    pub fn build(self) -> Result<CompletedTradeAvgClosingMcap, BuildError> {
        Ok(CompletedTradeAvgClosingMcap {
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
