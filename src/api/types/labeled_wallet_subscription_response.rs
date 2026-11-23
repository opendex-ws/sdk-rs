pub use crate::prelude::*;

/// Response of the subscribe and unsubscribe endpoints.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct LabeledWalletSubscriptionResponse {
    pub chain: LabeledWalletSubscriptionResponseChain,
    /// State after the call. Both endpoints are idempotent.
    pub subscribed: bool,
    #[serde(rename = "walletAddress")]
    pub wallet_address: Address,
}

impl LabeledWalletSubscriptionResponse {
    pub fn builder() -> LabeledWalletSubscriptionResponseBuilder {
        <LabeledWalletSubscriptionResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LabeledWalletSubscriptionResponseBuilder {
    chain: Option<LabeledWalletSubscriptionResponseChain>,
    subscribed: Option<bool>,
    wallet_address: Option<Address>,
}

impl LabeledWalletSubscriptionResponseBuilder {
    pub fn chain(mut self, value: LabeledWalletSubscriptionResponseChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn subscribed(mut self, value: bool) -> Self {
        self.subscribed = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LabeledWalletSubscriptionResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](LabeledWalletSubscriptionResponseBuilder::chain)
    /// - [`subscribed`](LabeledWalletSubscriptionResponseBuilder::subscribed)
    /// - [`wallet_address`](LabeledWalletSubscriptionResponseBuilder::wallet_address)
    pub fn build(self) -> Result<LabeledWalletSubscriptionResponse, BuildError> {
        Ok(LabeledWalletSubscriptionResponse {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            subscribed: self
                .subscribed
                .ok_or_else(|| BuildError::missing_field("subscribed"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
