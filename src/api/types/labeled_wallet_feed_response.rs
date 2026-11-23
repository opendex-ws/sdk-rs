pub use crate::prelude::*;

/// Response of `GET /v2/wallets/feed`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct LabeledWalletFeedResponse {
    /// Matching swaps, newest first.
    pub swaps: Vec<LabeledWalletSwap>,
}

impl LabeledWalletFeedResponse {
    pub fn builder() -> LabeledWalletFeedResponseBuilder {
        <LabeledWalletFeedResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LabeledWalletFeedResponseBuilder {
    swaps: Option<Vec<LabeledWalletSwap>>,
}

impl LabeledWalletFeedResponseBuilder {
    pub fn swaps(mut self, value: Vec<LabeledWalletSwap>) -> Self {
        self.swaps = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LabeledWalletFeedResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`swaps`](LabeledWalletFeedResponseBuilder::swaps)
    pub fn build(self) -> Result<LabeledWalletFeedResponse, BuildError> {
        Ok(LabeledWalletFeedResponse {
            swaps: self
                .swaps
                .ok_or_else(|| BuildError::missing_field("swaps"))?,
        })
    }
}
