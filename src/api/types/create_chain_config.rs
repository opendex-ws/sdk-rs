pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateChainConfig {
    pub amount: SwapAmountType,
    pub chain: SupportedChainName,
    #[serde(rename = "prioritySettings")]
    pub priority_settings: PrioritySettings,
    #[serde(rename = "walletAddress")]
    #[serde(default)]
    pub wallet_address: Address,
}

impl CreateChainConfig {
    pub fn builder() -> CreateChainConfigBuilder {
        <CreateChainConfigBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateChainConfigBuilder {
    amount: Option<SwapAmountType>,
    chain: Option<SupportedChainName>,
    priority_settings: Option<PrioritySettings>,
    wallet_address: Option<Address>,
}

impl CreateChainConfigBuilder {
    pub fn amount(mut self, value: SwapAmountType) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn priority_settings(mut self, value: PrioritySettings) -> Self {
        self.priority_settings = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateChainConfig`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](CreateChainConfigBuilder::amount)
    /// - [`chain`](CreateChainConfigBuilder::chain)
    /// - [`priority_settings`](CreateChainConfigBuilder::priority_settings)
    /// - [`wallet_address`](CreateChainConfigBuilder::wallet_address)
    pub fn build(self) -> Result<CreateChainConfig, BuildError> {
        Ok(CreateChainConfig {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            priority_settings: self
                .priority_settings
                .ok_or_else(|| BuildError::missing_field("priority_settings"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
