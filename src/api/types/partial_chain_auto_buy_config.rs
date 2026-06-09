pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PartialChainAutoBuyConfig {
    #[serde(rename = "prioritySettings")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority_settings: Option<PartialChainAutoBuyPrioritySettings>,
    #[serde(rename = "swapAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swap_amount: Option<SwapAmountType>,
    #[serde(rename = "walletAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet_address: Option<Address>,
}

impl PartialChainAutoBuyConfig {
    pub fn builder() -> PartialChainAutoBuyConfigBuilder {
        <PartialChainAutoBuyConfigBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PartialChainAutoBuyConfigBuilder {
    priority_settings: Option<PartialChainAutoBuyPrioritySettings>,
    swap_amount: Option<SwapAmountType>,
    wallet_address: Option<Address>,
}

impl PartialChainAutoBuyConfigBuilder {
    pub fn priority_settings(mut self, value: PartialChainAutoBuyPrioritySettings) -> Self {
        self.priority_settings = Some(value);
        self
    }

    pub fn swap_amount(mut self, value: SwapAmountType) -> Self {
        self.swap_amount = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PartialChainAutoBuyConfig`].
    pub fn build(self) -> Result<PartialChainAutoBuyConfig, BuildError> {
        Ok(PartialChainAutoBuyConfig {
            priority_settings: self.priority_settings,
            swap_amount: self.swap_amount,
            wallet_address: self.wallet_address,
        })
    }
}
