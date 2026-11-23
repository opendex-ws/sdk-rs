pub use crate::prelude::*;

/// The platform fee. When the input is the native token it is paid on top
/// of `amountIn`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TradeQuoteResponsePlatformFee {
    /// Platform fee in the chain's native token (SOL).
    #[serde(with = "crate::core::number_serializers")]
    pub native: f64,
    /// Exact decimal string for `platformFee.native`.
    #[serde(rename = "nativeStr")]
    pub native_str: String,
    /// Platform fee in USD, at the current native-token price.
    #[serde(with = "crate::core::number_serializers")]
    pub usd: f64,
    /// Exact decimal string for `platformFee.usd`.
    #[serde(rename = "usdStr")]
    pub usd_str: String,
}

impl TradeQuoteResponsePlatformFee {
    pub fn builder() -> TradeQuoteResponsePlatformFeeBuilder {
        <TradeQuoteResponsePlatformFeeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeQuoteResponsePlatformFeeBuilder {
    native: Option<f64>,
    native_str: Option<String>,
    usd: Option<f64>,
    usd_str: Option<String>,
}

impl TradeQuoteResponsePlatformFeeBuilder {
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

    /// Consumes the builder and constructs a [`TradeQuoteResponsePlatformFee`].
    /// This method will fail if any of the following fields are not set:
    /// - [`native`](TradeQuoteResponsePlatformFeeBuilder::native)
    /// - [`native_str`](TradeQuoteResponsePlatformFeeBuilder::native_str)
    /// - [`usd`](TradeQuoteResponsePlatformFeeBuilder::usd)
    /// - [`usd_str`](TradeQuoteResponsePlatformFeeBuilder::usd_str)
    pub fn build(self) -> Result<TradeQuoteResponsePlatformFee, BuildError> {
        Ok(TradeQuoteResponsePlatformFee {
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
