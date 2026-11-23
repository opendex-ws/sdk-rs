pub use crate::prelude::*;

/// Current market capitalization of the token.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ActiveTradeCurrentMcap {
    /// Current token market capitalization in the chain’s native or quote-token currency. Use `nativeStr` when the exact decimal representation is required.
    #[serde(with = "crate::core::number_serializers")]
    pub native: f64,
    /// Exact decimal string representation of the current market capitalization in the chain’s native or quote-token currency.
    #[serde(rename = "nativeStr")]
    pub native_str: String,
    /// Current token market capitalization in USD.
    #[serde(with = "crate::core::number_serializers")]
    pub usd: f64,
    /// Exact decimal string representation of the current token market capitalization in USD.
    #[serde(rename = "usdStr")]
    pub usd_str: String,
}

impl ActiveTradeCurrentMcap {
    pub fn builder() -> ActiveTradeCurrentMcapBuilder {
        <ActiveTradeCurrentMcapBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ActiveTradeCurrentMcapBuilder {
    native: Option<f64>,
    native_str: Option<String>,
    usd: Option<f64>,
    usd_str: Option<String>,
}

impl ActiveTradeCurrentMcapBuilder {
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

    /// Consumes the builder and constructs a [`ActiveTradeCurrentMcap`].
    /// This method will fail if any of the following fields are not set:
    /// - [`native`](ActiveTradeCurrentMcapBuilder::native)
    /// - [`native_str`](ActiveTradeCurrentMcapBuilder::native_str)
    /// - [`usd`](ActiveTradeCurrentMcapBuilder::usd)
    /// - [`usd_str`](ActiveTradeCurrentMcapBuilder::usd_str)
    pub fn build(self) -> Result<ActiveTradeCurrentMcap, BuildError> {
        Ok(ActiveTradeCurrentMcap {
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
