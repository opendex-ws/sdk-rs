pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PolymarketActivationRequest {
    /// Must be the user's deposit wallet.
    pub deposit_wallet: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_profile: Option<PolymarketMarketProfile>,
}

impl PolymarketActivationRequest {
    pub fn builder() -> PolymarketActivationRequestBuilder {
        <PolymarketActivationRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketActivationRequestBuilder {
    deposit_wallet: Option<String>,
    market_profile: Option<PolymarketMarketProfile>,
}

impl PolymarketActivationRequestBuilder {
    pub fn deposit_wallet(mut self, value: impl Into<String>) -> Self {
        self.deposit_wallet = Some(value.into());
        self
    }

    pub fn market_profile(mut self, value: PolymarketMarketProfile) -> Self {
        self.market_profile = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PolymarketActivationRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`deposit_wallet`](PolymarketActivationRequestBuilder::deposit_wallet)
    pub fn build(self) -> Result<PolymarketActivationRequest, BuildError> {
        Ok(PolymarketActivationRequest {
            deposit_wallet: self
                .deposit_wallet
                .ok_or_else(|| BuildError::missing_field("deposit_wallet"))?,
            market_profile: self.market_profile,
        })
    }
}
