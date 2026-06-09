pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PairsResponse {
    #[serde(default)]
    pub pairs: Vec<LiquidityPairItem>,
}

impl PairsResponse {
    pub fn builder() -> PairsResponseBuilder {
        <PairsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PairsResponseBuilder {
    pairs: Option<Vec<LiquidityPairItem>>,
}

impl PairsResponseBuilder {
    pub fn pairs(mut self, value: Vec<LiquidityPairItem>) -> Self {
        self.pairs = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PairsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`pairs`](PairsResponseBuilder::pairs)
    pub fn build(self) -> Result<PairsResponse, BuildError> {
        Ok(PairsResponse {
            pairs: self
                .pairs
                .ok_or_else(|| BuildError::missing_field("pairs"))?,
        })
    }
}
