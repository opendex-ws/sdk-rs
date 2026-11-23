pub use crate::prelude::*;

/// Response containing market data for one or more token trading pairs.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenPairsResponse {
    /// Trading-pair market records with prices, liquidity, volume, platform, and creation-time information.
    pub pairs: Vec<TokenPairMarket>,
}

impl TokenPairsResponse {
    pub fn builder() -> TokenPairsResponseBuilder {
        <TokenPairsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenPairsResponseBuilder {
    pairs: Option<Vec<TokenPairMarket>>,
}

impl TokenPairsResponseBuilder {
    pub fn pairs(mut self, value: Vec<TokenPairMarket>) -> Self {
        self.pairs = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenPairsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`pairs`](TokenPairsResponseBuilder::pairs)
    pub fn build(self) -> Result<TokenPairsResponse, BuildError> {
        Ok(TokenPairsResponse {
            pairs: self
                .pairs
                .ok_or_else(|| BuildError::missing_field("pairs"))?,
        })
    }
}
