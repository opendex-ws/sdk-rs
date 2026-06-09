pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateBuyRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<SwapAmountType>,
    /// ID of a saved trade config preset. Mutually exclusive with `position`. The config's position settings are used and cannot be overridden; pass `amount` to override the config's default buy amount.
    #[serde(rename = "configId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config_id: Option<String>,
    #[serde(rename = "isDca")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_dca: Option<bool>,
    #[serde(rename = "orderSetting")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_setting: Option<V2OrderSetting>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<V2PositionRequest>,
    #[serde(rename = "tokenAddress")]
    #[serde(default)]
    pub token_address: Address,
    #[serde(rename = "walletAddress")]
    #[serde(default)]
    pub wallet_address: Address,
}

impl CreateBuyRequest {
    pub fn builder() -> CreateBuyRequestBuilder {
        <CreateBuyRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateBuyRequestBuilder {
    amount: Option<SwapAmountType>,
    config_id: Option<String>,
    is_dca: Option<bool>,
    order_setting: Option<V2OrderSetting>,
    position: Option<V2PositionRequest>,
    token_address: Option<Address>,
    wallet_address: Option<Address>,
}

impl CreateBuyRequestBuilder {
    pub fn amount(mut self, value: SwapAmountType) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn config_id(mut self, value: impl Into<String>) -> Self {
        self.config_id = Some(value.into());
        self
    }

    pub fn is_dca(mut self, value: bool) -> Self {
        self.is_dca = Some(value);
        self
    }

    pub fn order_setting(mut self, value: V2OrderSetting) -> Self {
        self.order_setting = Some(value);
        self
    }

    pub fn position(mut self, value: V2PositionRequest) -> Self {
        self.position = Some(value);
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

    /// Consumes the builder and constructs a [`CreateBuyRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_address`](CreateBuyRequestBuilder::token_address)
    /// - [`wallet_address`](CreateBuyRequestBuilder::wallet_address)
    pub fn build(self) -> Result<CreateBuyRequest, BuildError> {
        Ok(CreateBuyRequest {
            amount: self.amount,
            config_id: self.config_id,
            is_dca: self.is_dca,
            order_setting: self.order_setting,
            position: self.position,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
