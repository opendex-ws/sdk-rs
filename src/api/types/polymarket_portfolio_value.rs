pub use crate::prelude::*;

/// Portfolio value from the Polymarket Data API, unchanged.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PolymarketPortfolioValue {
    pub data: PolymarketPortfolioValueData,
}

impl PolymarketPortfolioValue {
    pub fn builder() -> PolymarketPortfolioValueBuilder {
        <PolymarketPortfolioValueBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketPortfolioValueBuilder {
    data: Option<PolymarketPortfolioValueData>,
}

impl PolymarketPortfolioValueBuilder {
    pub fn data(mut self, value: PolymarketPortfolioValueData) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PolymarketPortfolioValue`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](PolymarketPortfolioValueBuilder::data)
    pub fn build(self) -> Result<PolymarketPortfolioValue, BuildError> {
        Ok(PolymarketPortfolioValue {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
