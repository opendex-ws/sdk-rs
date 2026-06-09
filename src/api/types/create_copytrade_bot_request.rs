pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateCopytradeBotRequest {
    pub amount: V2CopyTradeAmountType,
    pub chain: SupportedChainName,
    #[serde(rename = "copyWalletId")]
    #[serde(default)]
    pub copy_wallet_id: String,
    pub position: V2PositionRequest,
    #[serde(rename = "walletAddress")]
    #[serde(default)]
    pub wallet_address: Address,
}

impl CreateCopytradeBotRequest {
    pub fn builder() -> CreateCopytradeBotRequestBuilder {
        <CreateCopytradeBotRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateCopytradeBotRequestBuilder {
    amount: Option<V2CopyTradeAmountType>,
    chain: Option<SupportedChainName>,
    copy_wallet_id: Option<String>,
    position: Option<V2PositionRequest>,
    wallet_address: Option<Address>,
}

impl CreateCopytradeBotRequestBuilder {
    pub fn amount(mut self, value: V2CopyTradeAmountType) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn copy_wallet_id(mut self, value: impl Into<String>) -> Self {
        self.copy_wallet_id = Some(value.into());
        self
    }

    pub fn position(mut self, value: V2PositionRequest) -> Self {
        self.position = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateCopytradeBotRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](CreateCopytradeBotRequestBuilder::amount)
    /// - [`chain`](CreateCopytradeBotRequestBuilder::chain)
    /// - [`copy_wallet_id`](CreateCopytradeBotRequestBuilder::copy_wallet_id)
    /// - [`position`](CreateCopytradeBotRequestBuilder::position)
    /// - [`wallet_address`](CreateCopytradeBotRequestBuilder::wallet_address)
    pub fn build(self) -> Result<CreateCopytradeBotRequest, BuildError> {
        Ok(CreateCopytradeBotRequest {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            copy_wallet_id: self
                .copy_wallet_id
                .ok_or_else(|| BuildError::missing_field("copy_wallet_id"))?,
            position: self
                .position
                .ok_or_else(|| BuildError::missing_field("position"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
