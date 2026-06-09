pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateSellRequest {
    #[serde(rename = "executionSettings")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub execution_settings: Option<SellExecutionSettings>,
    #[serde(rename = "sellType")]
    pub sell_type: CreateSellType,
    #[serde(rename = "tokenAddress")]
    #[serde(default)]
    pub token_address: Address,
    #[serde(rename = "walletAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet_address: Option<Address>,
}

impl CreateSellRequest {
    pub fn builder() -> CreateSellRequestBuilder {
        <CreateSellRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateSellRequestBuilder {
    execution_settings: Option<SellExecutionSettings>,
    sell_type: Option<CreateSellType>,
    token_address: Option<Address>,
    wallet_address: Option<Address>,
}

impl CreateSellRequestBuilder {
    pub fn execution_settings(mut self, value: SellExecutionSettings) -> Self {
        self.execution_settings = Some(value);
        self
    }

    pub fn sell_type(mut self, value: CreateSellType) -> Self {
        self.sell_type = Some(value);
        self
    }

    pub fn token_address(mut self, value: Address) -> Self {
        self.token_address = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateSellRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`sell_type`](CreateSellRequestBuilder::sell_type)
    /// - [`token_address`](CreateSellRequestBuilder::token_address)
    pub fn build(self) -> Result<CreateSellRequest, BuildError> {
        Ok(CreateSellRequest {
            execution_settings: self.execution_settings,
            sell_type: self
                .sell_type
                .ok_or_else(|| BuildError::missing_field("sell_type"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
            wallet_address: self.wallet_address,
        })
    }
}
