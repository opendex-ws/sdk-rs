pub use crate::prelude::*;

/// Current value of the tokens still held.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ActiveTradeCurrentValue {
    /// Current value of the tokens still held. `0` once nothing remains.
    #[serde(with = "crate::core::number_serializers")]
    pub native: f64,
    /// Exact decimal representation of currentValue.native in the chain's native or quote-token currency.
    #[serde(rename = "nativeStr")]
    pub native_str: String,
    /// Current value of the remaining trade position in USD. Returns 0 when no tokens remain.
    #[serde(with = "crate::core::number_serializers")]
    pub usd: f64,
    /// Exact decimal representation of currentValue.usd in USD.
    #[serde(rename = "usdStr")]
    pub usd_str: String,
}

impl ActiveTradeCurrentValue {
    pub fn builder() -> ActiveTradeCurrentValueBuilder {
        <ActiveTradeCurrentValueBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ActiveTradeCurrentValueBuilder {
    native: Option<f64>,
    native_str: Option<String>,
    usd: Option<f64>,
    usd_str: Option<String>,
}

impl ActiveTradeCurrentValueBuilder {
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

    /// Consumes the builder and constructs a [`ActiveTradeCurrentValue`].
    /// This method will fail if any of the following fields are not set:
    /// - [`native`](ActiveTradeCurrentValueBuilder::native)
    /// - [`native_str`](ActiveTradeCurrentValueBuilder::native_str)
    /// - [`usd`](ActiveTradeCurrentValueBuilder::usd)
    /// - [`usd_str`](ActiveTradeCurrentValueBuilder::usd_str)
    pub fn build(self) -> Result<ActiveTradeCurrentValue, BuildError> {
        Ok(ActiveTradeCurrentValue {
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
