pub use crate::prelude::*;

/// Maps each supported native asset or network symbol to its current price in USD.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct NativePricesResponse {
    /// Maps `SOL` and `RH` to that native asset's current price in USD in numeric and exact-string forms.
    pub prices: HashMap<String, NativePriceValue>,
}

impl NativePricesResponse {
    pub fn builder() -> NativePricesResponseBuilder {
        <NativePricesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct NativePricesResponseBuilder {
    prices: Option<HashMap<String, NativePriceValue>>,
}

impl NativePricesResponseBuilder {
    pub fn prices(mut self, value: HashMap<String, NativePriceValue>) -> Self {
        self.prices = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`NativePricesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`prices`](NativePricesResponseBuilder::prices)
    pub fn build(self) -> Result<NativePricesResponse, BuildError> {
        Ok(NativePricesResponse {
            prices: self
                .prices
                .ok_or_else(|| BuildError::missing_field("prices"))?,
        })
    }
}
