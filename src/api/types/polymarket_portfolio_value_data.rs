pub use crate::prelude::*;

/// Value of the open positions.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PolymarketPortfolioValueData {
    pub proxy_wallet: String,
    /// USD value.
    #[serde(with = "crate::core::number_serializers")]
    pub value: f64,
}

impl PolymarketPortfolioValueData {
    pub fn builder() -> PolymarketPortfolioValueDataBuilder {
        <PolymarketPortfolioValueDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketPortfolioValueDataBuilder {
    proxy_wallet: Option<String>,
    value: Option<f64>,
}

impl PolymarketPortfolioValueDataBuilder {
    pub fn proxy_wallet(mut self, value: impl Into<String>) -> Self {
        self.proxy_wallet = Some(value.into());
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PolymarketPortfolioValueData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`proxy_wallet`](PolymarketPortfolioValueDataBuilder::proxy_wallet)
    /// - [`value`](PolymarketPortfolioValueDataBuilder::value)
    pub fn build(self) -> Result<PolymarketPortfolioValueData, BuildError> {
        Ok(PolymarketPortfolioValueData {
            proxy_wallet: self
                .proxy_wallet
                .ok_or_else(|| BuildError::missing_field("proxy_wallet"))?,
            value: self
                .value
                .ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}
