pub use crate::prelude::*;

/// Query parameters for polymarket_activation_status
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PolymarketActivationStatusQueryRequest {
    /// Exchange to check. Default `normal`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub market_profile: Option<PolymarketMarketProfile>,
    /// Must be the user's deposit wallet if sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deposit_wallet: Option<String>,
}

impl PolymarketActivationStatusQueryRequest {
    pub fn builder() -> PolymarketActivationStatusQueryRequestBuilder {
        <PolymarketActivationStatusQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketActivationStatusQueryRequestBuilder {
    market_profile: Option<PolymarketMarketProfile>,
    deposit_wallet: Option<String>,
}

impl PolymarketActivationStatusQueryRequestBuilder {
    pub fn market_profile(mut self, value: PolymarketMarketProfile) -> Self {
        self.market_profile = Some(value);
        self
    }

    pub fn deposit_wallet(mut self, value: impl Into<String>) -> Self {
        self.deposit_wallet = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PolymarketActivationStatusQueryRequest`].
    pub fn build(self) -> Result<PolymarketActivationStatusQueryRequest, BuildError> {
        Ok(PolymarketActivationStatusQueryRequest {
            market_profile: self.market_profile,
            deposit_wallet: self.deposit_wallet,
        })
    }
}

